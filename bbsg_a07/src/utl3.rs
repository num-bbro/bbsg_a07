use crate::dcl::PeaAssVar;
//use crate::dcl::VarType;
//use crate::dcl::VarType;
use crate::dcl::DNM;
//use crate::stg3::AojInfo;
//use crate::utl2::add_2_sum;
use crate::utl2::ass_reorder;
//use crate::utl2::fld_2_var;
use crate::utl2::tab_row_popu;
//use crate::utl2::val_2_form;
use crate::utl2::ScriptParam;
//use std::collections::HashMap;

pub fn ass_var_aoj(sc: &mut ScriptParam) -> Vec<Vec<String>> {
    let dum = vec![vec!["1.1".to_string()]];
    //println!("ass var prv sc:{sc:?}");
    let buf = std::fs::read(format!("{DNM}/000-aojrw.bin")).unwrap();
    let Ok((mut assv0, _)): Result<(Vec<PeaAssVar>, usize), _> =
        bincode::decode_from_slice(&buf[..], bincode::config::standard())
    else {
        return dum;
    };
    /*
    let buf = std::fs::read(format!("{DNM}/000-aojm.bin")).unwrap();
    let Ok((aojm, _)): Result<(HashMap<String, AojInfo>, usize), _> =
        bincode::decode_from_slice(&buf[..], bincode::config::standard())
    else {
        return dum;
    };
    */
    if !sc.pvid.is_empty() {
        assv0 = assv0
            .into_iter()
            .filter(|a| a.pvid == sc.pvid)
            .collect::<_>();
    }
    ass_reorder(&mut assv0, sc);
    /*
    println!("AOJ : {}", assv0.len());
    for a in assv0.iter() {
        let n = a.vy[VarType::NoHmChgEvTr.tousz()].len();
        println!("aoj {} - {n}", a.aoj);
    }
    */
    tab_row_popu(sc, &assv0, "A")

    /*
    assv0.sort_by(|a, b| {
        let a0 = a.v[VarType::Uc1Rank.tousz()].v
            + a.v[VarType::Uc2Rank.tousz()].v
            + a.v[VarType::Uc3Rank.tousz()].v;
        let b0 = b.v[VarType::Uc1Rank.tousz()].v
            + b.v[VarType::Uc2Rank.tousz()].v
            + b.v[VarType::Uc3Rank.tousz()].v;
        a0.partial_cmp(&b0).unwrap()
    });
    println!("ass: {}", assv0.len());
    let mut vv = Vec::<Vec<String>>::new();
    let mut vsm = Vec::<f32>::new();
    for (i, a) in assv0.iter().enumerate() {
        if sc.lmt > 0 && i >= sc.lmt {
            break;
        }
        let mut v = Vec::<String>::new();
        v.push((i + 1).to_string());
        let aojx = if let Some(ao) = aojm.get(&a.aoj) {
            ao.name.clone().unwrap_or(String::new()).to_string()
            //format!("{}-{}", a.aoj, nm)
        } else {
            a.aoj.clone()
        };
        let aojx = format!("{aojx} ({})", a.aoj);
        v.push(aojx);
        let mut vas = Vec::<f32>::new();
        for (fd, pn) in sc.fld.iter().zip(sc.pan.iter()).skip(2) {
            let i = fld_2_var(fd).tousz();
            let va = a.v[i].v;
            let vp = val_2_form(va, pn.as_str());
            if sc.sum {
                vas.push(va);
            }
            v.push(vp);
        }
        if sc.sum {
            vsm = add_2_sum(vsm, vas);
        }
        vv.push(v);
    }
    if sc.sum {
        let mut v = Vec::<String>::new();
        v.push("".to_string());
        v.push("".to_string());
        for (i, va) in vsm.iter().enumerate() {
            let pn = sc.pan[i + 2].clone();
            let mut vp = val_2_form(*va, pn.as_str());
            if pn == "P" {
                vp = "".to_string();
            }
            v.push(vp);
        }
        vv.push(v);
    }
    vv
        */
}

pub fn ass_var_aoj_tr(sc: &mut ScriptParam) -> Vec<Vec<String>> {
    let dum = vec![vec!["1.1".to_string()]];
    if sc.aojcd.is_empty() {
        return dum;
    }
    let aojcd = sc.aojcd[0].to_string();
    println!("AOJCD = {:?}", aojcd);

    //println!("ass var prv sc:{sc:?}");
    //    let fnm = format!("{DNM}/AOJ-{k}-assrw.bin");
    let buf = std::fs::read(format!("{DNM}/AOJ-{aojcd}-assrw.bin")).unwrap();
    let Ok((mut assv0, _)): Result<(Vec<PeaAssVar>, usize), _> =
        bincode::decode_from_slice(&buf[..], bincode::config::standard())
    else {
        return dum;
    };
    /*
    let buf = std::fs::read(format!("{DNM}/000-aojm.bin")).unwrap();
    let Ok((aojm, _)): Result<(HashMap<String, AojInfo>, usize), _> =
        bincode::decode_from_slice(&buf[..], bincode::config::standard())
    else {
        return dum;
    };
    if !sc.pvid.is_empty() {
        assv0 = assv0
            .into_iter()
            .filter(|a| a.pvid == sc.pvid)
            .collect::<_>();
    }
    */
    ass_reorder(&mut assv0, sc);
    tab_row_popu(sc, &assv0, "T")

    /*
    assv0.sort_by(|a, b| {
        let a0 = a.v[VarType::Uc1Rank.tousz()].v
            + a.v[VarType::Uc2Rank.tousz()].v
            + a.v[VarType::Uc3Rank.tousz()].v;
        let b0 = b.v[VarType::Uc1Rank.tousz()].v
            + b.v[VarType::Uc2Rank.tousz()].v
            + b.v[VarType::Uc3Rank.tousz()].v;
        a0.partial_cmp(&b0).unwrap()
    });
    println!("ass: {}", assv0.len());
    let mut vv = Vec::<Vec<String>>::new();
    let mut vsm = Vec::<f32>::new();
    for (i, a) in assv0.iter().enumerate() {
        if sc.lmt > 0 && i >= sc.lmt {
            break;
        }
        //println!("   SBID: {}", a.sbid);
        if sc.sbid.len() == 3 && a.sbid != sc.sbid {
            continue;
        }
        let mut v = Vec::<String>::new();
        v.push((i + 1).to_string());
        v.push(a.peano.clone());
        let mut vas = Vec::<f32>::new();
        for (fd, pn) in sc.fld.iter().zip(sc.pan.iter()).skip(2) {
            let i = fld_2_var(fd).tousz();
            let va = a.v[i].v;
            let vp = val_2_form(va, pn.as_str());
            if sc.sum {
                vas.push(va);
            }
            v.push(vp);
        }
        if sc.sum {
            vsm = add_2_sum(vsm, vas);
        }
        vv.push(v);
    }
    if sc.sum {
        let mut v = Vec::<String>::new();
        v.push("".to_string());
        v.push("".to_string());
        for (i, va) in vsm.iter().enumerate() {
            let pn = sc.pan[i + 2].clone();
            let mut vp = val_2_form(*va, pn.as_str());
            if pn == "P" {
                vp = "".to_string();
            }
            v.push(vp);
        }
        vv.push(v);
    }
    vv
        */
}
