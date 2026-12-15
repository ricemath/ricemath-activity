import re
def conv(text):
    out=[]
    for ln in text.split('\n'):
        ind=re.match(r' *',ln).group(0); s=ln.strip()
        m=re.match(r'use ricemath_activity::\{(.*)\};$',s)
        if m and len(ln)>72:
            out+= [ind+'use ricemath_activity::{',ind+'    '+m.group(1)+',',ind+'};'];continue
        m=re.match(r'\|x: &\[f64\], out: &mut \[f64\]\| (wilson_ln_gamma\(.*\));$',s)
        if m and len(ln)>72:
            i2=ind[:-4]
            out[-1]=i2+'let activity = |x: &[f64], out: &mut [f64]| {'
            out+= [ind+m.group(1),i2+'};'];continue
        if s.startswith('wilson_ln_gamma(&lambda, 350.0'):
            out+=[ind+'wilson_ln_gamma(']+[ind+'    '+a+',' for a in ['&lambda','350.0','&x','&mut work','&mut ln_gamma']]+[ind+')?; // 350 K'];continue
        if s.startswith('let result = wilson_ln_gamma(&lambda, 0.0'):
            out+=[ind+'let result = wilson_ln_gamma(']+[ind+'    '+a+',' for a in ['&lambda','0.0','&[0.4, 0.6]','&mut work','&mut ln_gamma']]+[ind+');'];continue
        if s=='// Example parameters; replace them with parameters fitted for your mixture.':
            out+=[ind+'// Example parameters; replace them with parameters fitted',ind+'// for your mixture.'];continue
        if s=='// The temperature must be more than 0 K, so this call gives an error.':
            out+=[ind+'// The temperature must be more than 0 K, so this call',ind+'// gives an error.'];continue
        out.append(ln)
    return '\n'.join(out)
r=open('README.md').read()
parts=r.split('\n```')
for i in range(1,len(parts),2):
    if parts[i].startswith('rust'):
        parts[i]=conv(parts[i])
r='\n```'.join(parts)
r=r.replace("pub fn wilson_gibbs_excess<T: Float>(lambda: &Interaction<'_, T>, t: T, x: &[T]) -> Result<T, Error>","pub fn wilson_gibbs_excess<T: Float>(\n    lambda: &Interaction<'_, T>,\n    t: T,\n    x: &[T],\n) -> Result<T, Error>")
for n,ret in [('margules_ln_gamma','[T; 2]'),('margules_gibbs_excess','T'),('van_laar_ln_gamma','[T; 2]'),('van_laar_gibbs_excess','T')]:
    r=r.replace('pub fn %s<T: Float>(a12: T, a21: T, x1: T) -> Result<%s, Error>'%(n,ret),'pub fn %s<T: Float>(\n    a12: T,\n    a21: T,\n    x1: T,\n) -> Result<%s, Error>'%(n,ret))
open('README.md','w').write(r)
t=open('tests/doc_examples.rs').read().split('\n')
head='\n'.join(t[:600]); tail='\n'.join(t[600:])
open('tests/doc_examples.rs','w').write(conv(head)+'\n'+tail)
