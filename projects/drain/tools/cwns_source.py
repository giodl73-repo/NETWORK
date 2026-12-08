"""Verify the original EPA PDF and deterministically extract its four categories."""
import hashlib
import io
import json
from pathlib import Path
import re
import sys
import pypdf

ROOT = Path(__file__).resolve().parents[1]
VERSION = '6.11.0'


def tenths(text):
    assert re.fullmatch(r'\d+\.\d', text)
    return int(text.replace('.', ''))


def derive():
    assert pypdf.__version__ == VERSION, f'Install pinned pypdf {VERSION}'
    custody = json.loads((ROOT / 'data/cwns/custody.json').read_text(encoding='utf-8'))
    raw = (ROOT / 'data/cwns/2022-cwns-summary.pdf').read_bytes()
    assert len(raw) == custody['bytes'] and hashlib.sha256(raw).hexdigest() == custody['sha256']
    reader = pypdf.PdfReader(io.BytesIO(raw))
    assert len(reader.pages) == 2
    pages = [' '.join(page.extract_text().split()) for page in reader.pages]
    assert '832F24005' in pages[1]
    total = re.search(r'total nationwide reported needs are \$(\d+\.\d) billion as of January 1, 2022', pages[0])
    assert total and 'January 2022 dollars in billions' in pages[0]
    horizon = re.search(r'over the next (\d+) years', pages[0])
    assert horizon and int(horizon[1]) == 20
    categories = []
    for key, heading, title in [('wastewater','WASTEWATER','Wastewater'),
                                ('stormwater','STORMWATER','Stormwater'),
                                ('nonpoint','NONPOINT SOURCE CONTROL','Nonpoint source control'),
                                ('decentralized','DECENTRALIZED','Decentralized wastewater treatment')]:
        match = re.search(re.escape(heading) + r' \$(\d+\.\d) Billion (\d+)% of Total', pages[1])
        assert match, heading
        categories.append(dict(id=key,title=title,source_heading=heading,page=2,
                               published_amount=f'${match[1]} Billion',
                               amount_tenths_billion=tenths(match[1]),published_share_percent=int(match[2])))
    excerpts = []
    for page, text in [(1,'over the next 20 years'),
                       (2,'the reported $630.1 billion likely underestimates the true nationwide need'),
                       (2,'most planning documents are designed for 5-10 years'),
                       (2,'The CWNS does not include Tribal wastewater needs'),
                       (2,'should not be interpreted as a request for additional federal funding')]:
        assert text in pages[page-1], text
        excerpts.append(dict(page=page,text=text))
    assert sum(row['amount_tenths_billion'] for row in categories) == tenths(total[1])
    assert sum(row['published_share_percent'] for row in categories) == 100
    return dict(source_id='epa-cwns-2022-summary-2026-10-24',publication='832F24005',
                url=custody['url'],captured_at=custody['captured_at'],raw_sha256=custody['sha256'],
                parser=f'pypdf {VERSION}',pages=2,scale='national',assessment_date='2022-01-01',
                price_basis='January 2022 USD',planning_horizon_years=20,
                total_published=f'${total[1]} billion',total_tenths_billion=tenths(total[1]),
                categories=categories,source_excerpts=excerpts,
                limitations=dict(reported_needs_may_be_incomplete=True,
                    tribal_wastewater_needs_included=False,additional_federal_funding_request=False,
                    planning_documents_may_cover_less_than_horizon=True))


def verify(write=False):
    value = derive()
    path = ROOT / 'fixtures/cwns/summary.json'
    if write:
        path.parent.mkdir(parents=True,exist_ok=True)
        path.write_bytes((json.dumps(value,indent=2)+'\n').encode())
    else:
        assert json.loads(path.read_text(encoding='utf-8')) == value, 'Normalized source differs'
    print('EPA original PDF hash, four category amounts/shares, total, price/horizon and source limitations verified')


if __name__ == '__main__':
    verify('--write' in sys.argv)
