"""Verify original USGS daily-values JSON and derive a complete frozen calendar."""
import datetime as dt
import hashlib
import json
import math
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[1]


def derive():
    custody = json.loads((ROOT / 'data/usgs/custody.json').read_text(encoding='utf-8'))
    rows, metadata = [], []
    for capture in custody['captures']:
        year = capture['water_year']
        raw = (ROOT / 'data/usgs' / capture['file']).read_bytes()
        assert len(raw) == capture['bytes'] and hashlib.sha256(raw).hexdigest() == capture['sha256']
        response = json.loads(raw)['value']
        assert len(response['timeSeries']) == 1
        series = response['timeSeries'][0]
        site, variable = series['sourceInfo'], series['variable']
        assert site['siteCode'][0]['value'] == '09380000' and site['siteCode'][0]['agencyCode'] == 'USGS'
        assert site['siteName'] == 'COLORADO RIVER AT LEES FERRY, AZ'
        assert variable['variableCode'][0]['value'] == '00060'
        assert variable['unit']['unitCode'] == 'ft3/s'
        assert variable['options']['option'] == [{'value':'Mean','name':'Statistic','optionCode':'00003'}]
        assert len(series['values']) == 1
        values = series['values'][0]
        start, end = dt.date(year-1,10,1), dt.date(year,9,30)
        observed = {}
        for value in values['value']:
            date = dt.date.fromisoformat(value['dateTime'][:10])
            assert start <= date <= end and date not in observed
            number = float(value['value'])
            assert math.isfinite(number)
            # The source sentinel is missing, never a zero or an observed flow.
            cfs = None if number == variable['noDataValue'] else number
            assert cfs is None or cfs >= 0
            observed[date] = dict(date=date.isoformat(),water_year=year,
                                  published=value['value'],cfs=cfs,
                                  qualifiers=value['qualifiers'],status='no_data' if cfs is None else 'reported')
        date = start
        while date <= end:
            rows.append(observed.get(date,dict(date=date.isoformat(),water_year=year,
                        published=None,cfs=None,qualifiers=[],status='not_returned')))
            date += dt.timedelta(days=1)
        metadata.append(dict(water_year=year,source_info=site,variable=variable,
                             qualifier_definitions=values['qualifier'],query_info=response['queryInfo'],
                             notes=values.get('note',[])))
    assert [c['water_year'] for c in custody['captures']] == [2023,2024]
    assert len(rows) == 731
    return dict(source_id='usgs-lees-ferry-wy2023-2024-2026-10-24',
                station='09380000',station_name='COLORADO RIVER AT LEES FERRY, AZ',
                scale='local',parameter='00060',statistic='00003',unit='ft3/s',
                captures=custody['captures'],metadata=metadata,days=rows)


def verify(write=False):
    value = derive()
    path = ROOT / 'fixtures/usgs/summary.json'
    if write:
        path.parent.mkdir(parents=True,exist_ok=True)
        path.write_bytes((json.dumps(value,indent=2,ensure_ascii=False)+'\n').encode())
    else:
        assert json.loads(path.read_text(encoding='utf-8')) == value, 'Normalized source differs'
    print('USGS original hashes, station/statistic, qualifiers and 731 calendar rows verified')


if __name__ == '__main__':
    verify('--write' in sys.argv)
