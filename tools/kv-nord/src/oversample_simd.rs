//! SIMULAÇÃO: subir e descer a taxa de 4 ou 8 vozes juntas. As contas são as de `Up4x2`, `Down4x2`,
//! `Up2x2` e `Down2x2`, na mesma ordem: o som sai igual bit a bit. Cada valor daqui é um canal.
use super::*;
use crate::simd::{pista, vhb, vhb_up, Linha, Vf, LMAX};

/// Linhas de várias vozes -> pistas (`linhas[j]` = a linha da voz `j`).
#[inline(always)]
fn junta<V: Vf, const L: usize, const D: usize>(n: usize, le: impl Fn(usize, usize) -> f32) -> Linha<V, L, D> {
    Linha::nova(|i| {
        let mut a = [0f32; LMAX];
        for (j, x) in a[..n].iter_mut().enumerate() {
            *x = le(j, i);
        }
        V::load(&a)
    })
}

impl<const L: usize, const D: usize> Line2<L, D> {
    #[inline(always)]
    fn le(&self, i: usize, c: usize) -> f32 {
        self.buf[self.w + i][c]
    }
    /// recebe a linha da pista `j`, canal `c`
    #[inline(always)]
    fn recebe<V: Vf>(&mut self, o: &Linha<V, L, D>, j: usize, c: usize) {
        if c == 0 {
            self.w = 0;
        }
        for (i, v) in o.last().iter().enumerate() {
            let x = pista(v, j);
            self.buf[i][c] = x;
            self.buf[i + L][c] = x;
        }
    }
}

impl<const L: usize, const D: usize> Line<L, D> {
    #[inline(always)]
    fn recebe<V: Vf>(&mut self, o: &Linha<V, L, D>, j: usize) {
        self.w = 0;
        for (i, v) in o.last().iter().enumerate() {
            let x = pista(v, j);
            self.buf[i] = x;
            self.buf[i + L] = x;
        }
    }
}

pub struct Desce4<V: Vf> {
    a: Linha<V, L2, D2>,
    b: Linha<V, L1, D1>,
}
impl<V: Vf> Desce4<V> {
    /// canal `c` de várias vozes
    #[inline(always)]
    pub fn junta2(v: &[&Down4x2], c: usize) -> Self {
        Self { a: junta(v.len(), |j, i| v[j].a.le(i, c)), b: junta(v.len(), |j, i| v[j].b.le(i, c)) }
    }
    #[inline(always)]
    pub fn junta1(v: &[&Down4]) -> Self {
        Self { a: junta(v.len(), |j, i| v[j].a.last()[i]), b: junta(v.len(), |j, i| v[j].b.last()[i]) }
    }
    #[inline(always)]
    pub fn solta2(&self, v: &mut Down4x2, j: usize, c: usize) {
        v.a.recebe(&self.a, j, c);
        v.b.recebe(&self.b, j, c);
    }
    #[inline(always)]
    pub fn solta1(&self, v: &mut Down4, j: usize) {
        v.a.recebe(&self.a, j);
        v.b.recebe(&self.b, j);
    }
    #[inline(always)]
    pub fn run(&mut self, x: [V; 4]) -> V {
        let c = coefs();
        self.a.push(x[0]);
        let y0 = vhb(self.a.last(), &c.c2);
        self.a.push(x[1]);
        self.a.push(x[2]);
        let y1 = vhb(self.a.last(), &c.c2);
        self.a.push(x[3]);
        self.b.push(y0);
        self.b.push(y1);
        vhb(self.b.last(), &c.c1)
    }
}

pub struct Sobe4<V: Vf> {
    a: Linha<V, U1, DU1>,
    b: Linha<V, U2, DU2>,
}
impl<V: Vf> Sobe4<V> {
    #[inline(always)]
    fn solta2(&self, v: &mut Up4x2, j: usize, c: usize) {
        v.a.recebe(&self.a, j, c);
        v.b.recebe(&self.b, j, c);
    }
    #[inline(always)]
    pub fn run(&mut self, x: V) -> [V; 4] {
        let c = coefs();
        self.a.push(x);
        let e = vhb_up(self.a.last(), &c.c1);
        self.b.push(e[0]);
        let o0 = vhb_up(self.b.last(), &c.c2);
        self.b.push(e[1]);
        let o1 = vhb_up(self.b.last(), &c.c2);
        [o0[0], o0[1], o1[0], o1[1]]
    }
}

/// Um canal do `Os4x2` (a curva fica com quem chama).
pub struct Satura4<V: Vf> {
    pub up: Sobe4<V>,
    pub down: Desce4<V>,
}
impl<V: Vf> Satura4<V> {
    #[inline(always)]
    pub fn junta(v: &[&Os4x2], c: usize) -> Self {
        Self {
            up: Sobe4 { a: junta(v.len(), |j, i| v[j].up.a.le(i, c)), b: junta(v.len(), |j, i| v[j].up.b.le(i, c)) },
            down: Desce4 { a: junta(v.len(), |j, i| v[j].down.a.le(i, c)), b: junta(v.len(), |j, i| v[j].down.b.le(i, c)) },
        }
    }
    #[inline(always)]
    pub fn solta(&self, v: &mut Os4x2, j: usize, c: usize) {
        self.up.solta2(&mut v.up, j, c);
        self.down.solta2(&mut v.down, j, c);
    }
}

pub struct Desce2<V: Vf> {
    b: Linha<V, L1, D1>,
}
impl<V: Vf> Desce2<V> {
    #[inline(always)]
    pub fn junta1(v: &[&Down2]) -> Self {
        Self { b: junta(v.len(), |j, i| v[j].b.last()[i]) }
    }
    #[inline(always)]
    pub fn solta1(&self, v: &mut Down2, j: usize) {
        v.b.recebe(&self.b, j);
    }
    #[inline(always)]
    pub fn run(&mut self, x: [V; 2]) -> V {
        self.b.push(x[0]);
        let y = vhb(self.b.last(), &coefs().c1);
        self.b.push(x[1]);
        y
    }
}

/// Um canal do `Os2x2`.
pub struct Satura2<V: Vf> {
    a: Linha<V, U1, DU1>,
    pub down: Desce2<V>,
}
impl<V: Vf> Satura2<V> {
    #[inline(always)]
    pub fn junta(v: &[&Os2x2], c: usize) -> Self {
        Self { a: junta(v.len(), |j, i| v[j].up.a.le(i, c)), down: Desce2 { b: junta(v.len(), |j, i| v[j].down.b.le(i, c)) } }
    }
    #[inline(always)]
    pub fn solta(&self, v: &mut Os2x2, j: usize, c: usize) {
        v.up.a.recebe(&self.a, j, c);
        v.down.b.recebe(&self.down.b, j, c);
    }
    #[inline(always)]
    pub fn sobe(&mut self, x: V) -> [V; 2] {
        self.a.push(x);
        vhb_up(self.a.last(), &coefs().c1)
    }
}
