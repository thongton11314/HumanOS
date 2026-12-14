#!/usr/bin/env python3
"""Render the same graph manifest as Mermaid to SVG and PNG, using Graphviz dot."""
from pathlib import Path
import json, subprocess, textwrap, hashlib
ROOT=Path(__file__).resolve().parents[1]
def quote(s): return json.dumps(s,ensure_ascii=False)
def wrap(s,n): return '\n'.join(textwrap.wrap(s,width=n,break_long_words=False,break_on_hyphens=False))
def main():
    graphs=json.loads((ROOT/'specification/graphs.json').read_text())['graphs']
    for g in graphs:
        p=ROOT/'docs/architecture'/g['id']
        # Stable styles and node roles, identical directed relationships to .mmd.
        direction='LR' if g['direction']=='LR' else 'TB'
        s=['digraph G {',f'graph [rankdir={direction}, bgcolor="white", pad="0.12", nodesep="0.23", ranksep="0.38", splines=polyline, outputorder=edgesfirst, dpi=185];','node [shape=box, style="rounded,filled", fontname="DejaVu Sans", fontsize=13, color="#9AABBC", fontcolor="#152B42", fillcolor="#F0F5FA", penwidth=1.1, margin="0.14,0.09"];','edge [fontname="DejaVu Sans", fontsize=10, color="#567087", fontcolor="#334D64", arrowsize=0.65];']
        for n in g['nodes']:
            lab=n['label']; color='#E7F2ED' if any(k in lab.lower() for k in ['kernel','human approval','human review','human authority','trusted confirmation','safety controller','independent reader']) else '#F0F5FA'
            if any(k in lab.lower() for k in ['deny','blocked','reject','unknown','quarantine','unsafe','failed','refuted']): color='#FFF0E5'
            s.append(f'{n["id"]} [label={quote(wrap(lab,27))},fillcolor="{color}"];')
        for e in g['edges']: s.append(f'{e["source"]} -> {e["target"]} [label={quote(wrap(e["label"],22))}];')
        s.append('}'); src='\n'.join(s)+'\n'; p.with_suffix('.dot').write_text(src)
        for fmt in ['svg','png']:
            subprocess.run(['dot','-T'+fmt,str(p.with_suffix('.dot')),'-o',str(p.with_suffix('.'+fmt))],check=True)
    manifest={str(p.relative_to(ROOT)):hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted((ROOT/'docs/architecture').glob('*')) if p.suffix in ['.dot','.svg','.png']}
    (ROOT/'specification/render-manifest.json').write_text(json.dumps({'graph_sha256':hashlib.sha256((ROOT/'specification/graphs.json').read_bytes()).hexdigest(),'files':manifest},indent=2)+'\n')
    print('Rendered',len(graphs),'graphs as SVG + PNG.')
if __name__=='__main__':main()
