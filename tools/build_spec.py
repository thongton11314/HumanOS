#!/usr/bin/env python3
"""Generate deterministic AI-readable projections. Standard library only; no network."""
import json,re,hashlib,sys
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
BASE=ROOT/'docs/design-baseline.md'
def dump(obj): return json.dumps(obj,ensure_ascii=False,indent=2)+'\n'
def refs(s):
    s=re.sub(r'\b([TCMFI])([0-9]{2})[–-]\1?([0-9]{2})\b',lambda m:','.join(m[1]+f'{i:02}' for i in range(int(m[2]),int(m[3])+1)),s)
    return sorted(set(re.findall(r'\b(?:CR-\d{2}|ADR-\d{2}|[CTMIF]\d{2}|G[0-5])\b',s)))
def build():
    base=BASE.read_text(); outputs={}; tables={}; section='00'; heading=''
    for line in base.splitlines():
        m=re.match(r'^# (\d\d) \|',line)
        if m: section=m[1]; heading=''
        if line.startswith('### '): heading=line[4:]
        if not line.startswith('|'): continue
        cells=[s.strip() for s in line.strip('|').split('|')]; first=cells[0]
        m=re.match(r'^(C\d\d|M\d\d|T\d\d|I\d\d|CR-\d\d|ADR-\d\d|G[0-5]|E\d\d|HCP-\d\d|H[0-6])(?:\b|:)',first)
        if not m: continue
        id=m[1]
        if heading=='Constitutional traceability': continue
        if id in tables: raise ValueError('Duplicate ID '+id+' '+heading)
        tables[id]={'id':id,'section':section,'heading':heading,'cells':cells,'references':refs(' '.join(cells[1:]))}
    future=re.search(r'^Future capability IDs: (.+)$',base,re.M).group(1)
    for id,desc in re.findall(r'(F\d\d) (.*?)(?=; F\d\d|\. No phenomenal|$)',future): tables[id]={'id':id,'section':'17','heading':'Future capability IDs','cells':[id,desc],'references':refs(desc)}
    expected={**{p:n for p,n in [('C',10),('M',13),('T',34),('I',16),('CR-',28),('ADR-',20),('E',8),('HCP-',6),('F',7)]}}
    for p,n in expected.items():
        missing=[f'{p}{i:02}' for i in range(1,n+1) if f'{p}{i:02}' not in tables]
        if missing: raise ValueError('Missing IDs: '+str(missing))
    def select(p): return [v for k,v in tables.items() if re.fullmatch(p,k)]
    groups={'constitution':r'C\d\d','requirements':r'[MF]\d\d','tests':r'T\d\d','invariants':r'I\d\d','decisions':r'ADR-\d\d','criticisms':r'CR-\d\d','release-gates':r'G[0-5]','protocol-contracts':r'HCP-\d\d','evolution-stages':r'E\d\d','research-horizons':r'H[0-6]'}
    assert [len(select(pattern)) for pattern in groups.values()]==[10,20,34,16,20,28,6,6,8,7], 'unexpected record counts'
    for name,pattern in groups.items(): outputs[f'specification/{name}.json']=dump({'version':'3.2','source':'docs/design-baseline.md','records':select(pattern)})
    graphfile=json.loads((ROOT/'specification/graphs.json').read_text()); graphs=graphfile['graphs']; assert [g['id'] for g in graphs]==[f'V{i:02}' for i in range(1,19)]
    links=[]
    for k,v in tables.items():
        for ref in v['references']:
            if ref not in tables: raise ValueError(f'{k}: unresolved {ref}')
            if ref!=k: links.append({'source':k,'target':ref,'relation':'explicit_document_reference'})
    for line in base.splitlines():
        if line.startswith('| C') and re.match(r'^\| C\d\d ',line):
            c=re.match(r'^\| (C\d\d)',line)[1]
            for t in refs(line):
                if t.startswith('T'): links.append({'source':c,'target':t,'relation':'constitutional_test'})
    supplement=re.search(r'^Traceability supplement: (.+)$',base,re.M)[1]
    for a,b in re.findall(r'((?:C\d\d/?)+) -> ((?:T\d\d,?)+)',supplement):
        for c in refs(a):
            for t in refs(b): links.append({'source':c,'target':t,'relation':'constitutional_test'})
    for c in ['C01','C08']:links.append({'source':c,'target':'T25','relation':'constitutional_test'})
    # Explicit topical mappings for retrieval only, not normative new release dependencies.
    mappings={
      'ADR-01':'T10 T19','ADR-02':'T11','ADR-03':'T10 T11','ADR-04':'T06 T07','ADR-05':'T07 T08','ADR-06':'T05 T06','ADR-07':'T10 T21','ADR-08':'T18','ADR-09':'T15 T16','ADR-10':'T13 T29','ADR-11':'T06','ADR-12':'T14 T30','ADR-13':'T10 T19 T34','ADR-14':'T22 T33','ADR-15':'T23 T24','ADR-16':'T27','ADR-17':'T29','ADR-18':'T26','ADR-19':'T30','ADR-20':'T28 T32',
      'I01':'T06 T07','I02':'T03 T05 T06','I03':'T20 T31','I04':'T13 T14','I05':'T10 T11','I06':'T08','I07':'T02 T11','I08':'T16 T17','I09':'T12 T18','I10':'T20 T33','I11':'T22','I12':'T10 T21 T34','I13':'T23','I14':'T26 T27','I15':'T29','I16':'T26',
      'CR-01':'T10 T19','CR-02':'T11 T20','CR-03':'T10 T11 T15 T16','CR-04':'T06','CR-05':'T02 T05 T06','CR-06':'T08','CR-07':'T02 T11','CR-08':'T14 T21','CR-09':'T10 T21','CR-10':'T15 T16 T18','CR-11':'T28','CR-12':'T34','CR-13':'T31','CR-14':'T23 T33','CR-15':'T22','CR-16':'T33'}
    for k,vs in mappings.items():
        for t in vs.split(): links.append({'source':k,'target':t,'relation':'reviewed_related_test_non_normative'})
    for g in graphs:
        ids={n['id'] for n in g['nodes']}; assert len(ids)==len(g['nodes']); assert all(e['source'] in ids and e['target'] in ids for e in g['edges']); assert all(s in [f'{i:02}' for i in range(1,21)] for s in g['sections'])
        for ref in g['refs']:
            if ref not in tables: raise ValueError(f'{g["id"]}: unresolved {ref}')
            links.append({'source':g['id'],'target':ref,'relation':'diagram_reference'})
        def safe(s): return s.replace('&','&amp;').replace('"','&quot;').replace('|','&#124;').replace('<','&lt;').replace('>','&gt;')
        m=[f'flowchart {g["direction"]}']+[f'    {n["id"]}["{safe(n["label"])}"]' for n in g['nodes']]+[f'    {e["source"]} -->|"{safe(e["label"])}"| {e["target"]}' for e in g['edges']]
        outputs[f'docs/architecture/{g["id"]}.mmd']='\n'.join(m)+'\n'
        # Index all referenced protocol contracts, horizons and stage IDs by section-specific diagram.
        for ref in ({'V08':[f'E{i:02}' for i in range(1,9)],'V11':[f'HCP-{i:02}' for i in range(1,7)],'V16':[f'H{i}' for i in range(7)],'V17':[f'G{i}' for i in range(6)]}.get(g['id'],[])):
            assert ref in tables
            links.append({'source':g['id'],'target':ref,'relation':'diagram_reference'})
    # Guard important negative transitions as design-level regression checks, not execution proofs.
    byid={g['id']:g for g in graphs}
    def edge(g,a,b): return any(e['source']==a and e['target']==b for e in byid[g]['edges'])
    assert edge('V07','UNKNOWN','RECONCILIATION') and not edge('V07','UNKNOWN','DISPATCHING') and not edge('V07','RECONCILIATION','DISPATCHING')
    assert edge('V08','E05','E06') and edge('V08','E06','E07') and not edge('V08','E04','E07')
    assert edge('V12','R','Q') and not edge('V12','R','X')
    assert edge('V14','S','Q') and not edge('V14','S','A')
    assert edge('V15','S','M') and not edge('V15','K','M')
    # All IDs indexed, even where no explicit edge exists; references don't assert coverage.
    links=sorted({(x['source'],x['target'],x['relation']) for x in links})
    valid_ids=set(tables)|{g['id'] for g in graphs}
    assert all(a in valid_ids and b in valid_ids for a,b,_ in links)
    assert {x for a,b,_ in links for x in (a,b)}==valid_ids, 'unlinked catalog ID'
    outputs['specification/traceability.json']=dump({'version':'3.2','semantics':'Explicit references and reviewed retrieval links only; not proof of test coverage or normative new requirements.','nodes':[{'id':k,'section':v['section']} for k,v in tables.items()]+[{'id':g['id'],'section':'20'} for g in graphs],'links':[dict(source=a,target=b,relation=c) for a,b,c in links]})
    outputs['specification/state-machines.json']=dump({'version':'3.2','status':'Descriptive transition projections, not executable state machine or complete wire ABI; guards and recovery semantics in Sections 08 and 10 prevail.','machines':[g for g in graphs if g['kind']=='state']})
    appendix='\n---\n# 20 | Machine-readable architecture atlas\n\nThe following 18 diagrams are descriptive projections of Sections 01–19. The normative prose and tables remain the source of truth. Diagram edges are not executable permissions, a complete state machine, or proof of safety. The companion package includes the same Mermaid source, structured design records, graph manifests, traceability and an offline validation script. All implementation/research acceptance tests remain unexecuted.\n\n### AI discovery and change control\n\nStart with `AGENTS.md`, `specification/architecture-index.json`, and the canonical Markdown. Resolve IDs through `specification/traceability.json`. Changes require a reviewed ADR where applicable, synchronized normative prose and graph definitions, regenerated projections, successful `python tools/build_spec.py --check`, and applicable implementation evidence. Never resolve a discrepancy by silently overriding policy or promoting an unverified capability.\n\n| Diagram | Source sections | Relevant IDs |\n|---|---|---|\n'
    for g in graphs: appendix+=f'| [{g["id"]} — {g["title"]}](#{g["id"].lower()}-{re.sub(r"[^a-z0-9 -]","",g["title"].lower()).replace(" ","-")}) | {", ".join(g["sections"])} | {", ".join(g["refs"])} |\n'
    for g in graphs:
        appendix+=f'\n### {g["id"]} {g["title"]}\n\n{g["description"]}\n\n```mermaid\n{outputs[f"docs/architecture/{g['id']}.mmd"]}```\n'
    outputs['HumanOS_Design_v3.2.md']=base.rstrip()+'\n'+appendix
    outputs['specification/architecture-index.json']=dump({'version':'3.2','normative_source':'docs/design-baseline.md','complete_document':'HumanOS_Design_v3.2.md','precedence':'Sections 01–19 normative prose and tables govern; diagrams and JSON are derived projections. On discrepancy stop and request review.','baseline_sha256':hashlib.sha256(base.encode()).hexdigest(),'counts':{k:len(select(v)) for k,v in groups.items()},'diagrams':[dict(id=g['id'],title=g['title'],sections=g['sections'],refs=g['refs'],source=f'docs/architecture/{g["id"]}.mmd',render=f'docs/architecture/{g["id"]}.png') for g in graphs],'generated_files':sorted(outputs)})
    return outputs
if __name__=='__main__':
    out=build(); check='--check' in sys.argv
    failures=[]
    for p,data in out.items():
        path=ROOT/p
        if check:
            if not path.exists() or path.read_text()!=data: failures.append(p)
        else: path.parent.mkdir(parents=True,exist_ok=True);path.write_text(data)
    if check:
        manifest_path=ROOT/'specification/render-manifest.json'
        if not manifest_path.is_file(): failures.append('specification/render-manifest.json')
        else:
            render=json.loads(manifest_path.read_text())
            if render['graph_sha256']!=hashlib.sha256((ROOT/'specification/graphs.json').read_bytes()).hexdigest(): failures.append('render-manifest graph hash')
            expected_renders={f'docs/architecture/V{i:02}.{ext}' for i in range(1,19) for ext in ('dot','svg','png')}
            if set(render['files'])!=expected_renders: failures.append('render-manifest file inventory')
            for path,digest in render['files'].items():
                f=ROOT/path
                if not f.is_file() or hashlib.sha256(f.read_bytes()).hexdigest()!=digest: failures.append(path)
    if failures: raise SystemExit('STALE OR MISSING: '+', '.join(failures))
    print(f'PASS: {len(out)} generated files; 18 diagrams; ID and reference integrity; selected forbidden-transition checks; deterministic output. In --check mode, render manifest hashes also verified. No implementation tests executed.')
