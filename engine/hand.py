import sys
p='crates/fetch/src/lib.rs'
s=open(p,encoding='utf-8',newline='').read()
M={'noreturn':('    if removed(dir) {\n        return;\n    }\n    drop(lock);\n    for _ in 0..pauses {\n        std::thread::sleep(REMOVE_PAUSE);\n        if removed(dir) {\n            return;\n        }\n    }','    let _ = removed(dir);\n    drop(lock);\n    for _ in 0..pauses {\n        std::thread::sleep(REMOVE_PAUSE);\n        let _ = removed(dir);\n    }'),
'artonly':('    !dir.exists()\n}','    !artifact.exists()\n}'),
'early':('    if removed(dir) {\n        return;\n    }\n    drop(lock);\n','    let _ = std::fs::remove_dir_all(dir.join(ARTIFACT));\n    drop(lock);\n    if removed(dir) {\n        return;\n    }\n'),
'droplock':('    if removed(dir) {\n        return;\n    }\n    drop(lock);\n','    drop(lock);\n    if removed(dir) {\n        return;\n    }\n'),
'artifact':('    if !artifact.exists() {\n        let _ = std::fs::remove_dir_all(dir);\n    }','    let _ = &artifact;\n    let _ = std::fs::remove_dir_all(dir);'),
'nofirst':('    let _ = std::fs::remove_dir_all(&artifact);\n    if !artifact.exists() {\n        let _ = std::fs::remove_dir_all(dir);\n    }','    let _ = artifact;\n    let _ = std::fs::remove_dir_all(dir);'),
'pauses':('REMOVE_PAUSES: u32 = 20','REMOVE_PAUSES: u32 = 0'),
'short':('REMOVE_PAUSES: u32 = 20','REMOVE_PAUSES: u32 = 10')}
a,b=M[sys.argv[1]]
assert s.count(a)==1
open(p,'w',encoding='utf-8',newline='').write(s.replace(a,b))
