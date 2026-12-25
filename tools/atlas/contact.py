import re,os
from PIL import Image
out=os.environ['DELTA_SCRATCH_DIR']+'/'
table=open('crates/client/src/render/frames.rs').read()
sprites={}
for group,n,r,block in re.findall(r'pub static (\w+): \[\[Frame; (\d+)\]; (\d+)\] = \[(.*?)\n\];',table,re.S):
    if group in ('BODIES','DRAGON','TILES','SPARKS'):
        atlas=Image.open('apps/client/assets/atlas/'+dict(BODIES='characters',DRAGON='dragon',TILES='environment',SPARKS='effects')[group]+'.png').convert('RGBA')
    for i,coords in enumerate(re.findall(r'f\(([^)]+)\)',block)):
        x,y,w,h,ax,ay=map(int,coords.split(','))
        sprites[group,i//int(n),i%int(n)]=(atlas.crop((x,y,x+w,y+h)),ax,ay)
def draw(key,x,y):
    img,u,v=sprites[key]
    sheet.alpha_composite(img,(x-u,y-v))
def canvas(w,h):
    global sheet
    sheet=Image.new('RGBA',(w,h),'#6daa5c')
def save(name,scale=4):
    sheet.resize((sheet.width*scale,sheet.height*scale),0).save(out+name+'.png')
def actor(who,dir,f,x,y,kind=None):
    draw(('SHADOW_SMALL',0,0),x,y)
    draw(('BODIES',who,dir*49+f),x,y)
    if kind!=None:draw(('WEAPONS',kind,dir*49+f),x,y)
def poses(who,d,kind,name):
    canvas(8*57,8*65)
    for row,(start,n) in enumerate([(0,6),(6,8),(14,7),(21,6),(27,6),(33,7),(40,2),(42,7)]):
        for i in range(n):
            actor(who,d,start+i,i*57+27,row*65+45,kind)
    save(name)
def compare():
    canvas(5*51,8*49)
    for d in range(5):
        for i in range(8):
            actor(i%4 if i<4 else 0,d,0,d*51+25,i*49+42,i-4 if i>=4 else None)
    save('compare',5)
def scene():
    canvas(300,144)
    for row in range(-1,13):
        for col in range(-1,7):
            draw(('TILES',0,(row+col*3+row*col)%4),48*col+24*(row%2),12*row)
    for i,x,y in [(0,40,90),(1,249,79),(2,183,63)]:
        draw(('SHADOW_LARGE',0,0),x,y)
        draw(('PROPS',i,i),x,y)
    for i,x,y in [(10,14,101),(9,63,93),(12,224,87),(8,270,91),(11,151,117),(10,95,75),(5,26,128)]:
        draw(('PROPS',i,i%4),x,y)
    for i in range(4):actor(i,1,0,85+i*44,100+i*8,0 if i==0 else None)
    save('scene',5)
def enemies():
    for who in range(1,4):
        poses(who,1,None,'e'+str(who))
    for who in range(4):
        canvas(7*56,7*58)
        for i in range(49):
            kind=None if who else (3 if i in range(21,27) else 1 if i in range(27,33) else 2 if i in range(33,40) else 0)
            actor(who,2,i,24+(i%7)*56,40+(i//7)*58,kind)
        save('side'+str(who))
def boss():
    for i in range(0,55,9):
        canvas(3*192,3*145)
        for j in range(min(55-i,9)):
            draw(('DRAGON',1,i+j),96+j%3*192,105+j//3*145)
        save('dr'+str(i))
    canvas(190*2,5*130)
    for i in range(5):
        for j,f in enumerate((0,27)):
            draw(('DRAGON',i,f),95+j*190,95+i*130)
    save('dragon')
def props():
    canvas(4*86,4*92)
    for i in range(4):
        for v in range(4):draw(('PROPS',i,v),43+86*v,82+92*i)
    save('trees')
    canvas(5*62,12*52)
    for i in range(4,15):
        for v in range(4):draw(('PROPS',i,v),40+70*v,41+52*(i-4))
    for v in range(5):draw(('CHEST',0,v),31+60*v,611)
    save('props')
def arena():
    canvas(340,180)
    for row in range(-1,15):
        for col in range(-1,8):
            x,y=48*col+24*(row%2),12*row
            draw(('TILES',8,(row+col*3+row*col)%4),x,y)
    for i,x,y in [(0,33,66),(2,290,61),(3,319,105)]:
        draw(('SHADOW_MEDIUM',0,0),x,y)
        draw(('PROPS',6,i),x,y)
    draw(('SHADOW_DRAGON',0,0),127,104)
    draw(('DRAGON',1,27),127,104)
    draw(('EXPLOSION',0,2),191,137)
    actor(0,3,17,243,156,3)
    for i,x,y in [(4,8,152),(5,30,164),(14,73,137),(13,100,150),(5,309,151)]:
        draw(('PROPS',i,i%4),x,y)
    save('arena')
def fx():
    canvas(380,378)
    for i in range(8):
        for f in range(4):draw(('SPARKS',i,f),10+f*15,16+i*35)
        for f in range(5):draw(('IMPACTS',i,f),82+f*34,16+i*35)
        draw(('FLAMES',0,i),249+i%4*32,200+i//4*28)
    for i in range(4):
        draw(('STARS',0,i),249+i*32,119)
        draw(('METEOR',0,i),248+i%2*52,65+i//2*92)
        for k in range(2):draw(('ORBS',k,i),249+i*32,291+k*20)
    for i in range(5):
        draw(('CLICK',0,i),245+i*28,261)
        draw(('DUST',0,i),256+i*24,340)
    for i in range(16):draw(('ARROWS',0,i),17+(i%8)*28,297+(i//8)*29)
    save('fx')
    canvas(300,280)
    for i in range(6):
        draw(('PILLAR',0,i),25+i*48,106)
        for k in range(5):draw(('AURAS',k,i),25+i*48,130+k*30)
    save('buffs')
    canvas(8*23,4*23)
    for i in range(32):
        draw(('SPELL_ICONS' if i<22 else 'ITEM_ICONS',0,i if i<22 else i-22),3+i%8*23,3+i//8*23)
    save('icons',8)
    canvas(455,420)
    for f in range(8):draw(('EXPLOSION',0,f),78+(f%3)*150,102+(f//3)*140)
    save('explosion')
    canvas(452,450)
    for f in range(6):draw(('WHIRL',0,f),110+(f%2)*226,95+(f//2)*150)
    save('whirl')
    for turn in (0,2,6,12):
        canvas(3*212,4*130)
        for k in range(2):
            for f in range(6):
                x,y=106+f%3*212,78+(f//3+k*2)*130
                draw(('SHADOW_SMALL',0,0),x,y)
                draw(('SWINGS',k,turn*6+f),x,y)
        save('swing'+str(turn))
    for k in range(4):
        canvas(560,480)
        for f in range(6):draw(('SHOCKWAVES',k,f),140+f%2*280,80+(f//2)*160)
        save('shock'+str(k))
def check():
    import collections
    expected=[('BODIES',4,245),('WEAPONS',4,245),('DRAGON',5,55),
              ('TILES',10,4),('EDGES',10,4),('PROPS',15,4),('CHEST',1,5),
              ('TOWER',1,3),('FLAGS',1,2),('CLIFFS',2,4),('CLOUDS',1,4)]
    expected.extend(('SHADOW_'+size,1,1) for size in ('SMALL','MEDIUM','LARGE','DRAGON'))
    expected.extend([('SPARKS',8,4),('ARROWS',1,16),('ORBS',2,4),('METEOR',1,4),('STARS',1,4),
                     ('CLICK',1,5),('SWINGS',2,96),('WHIRL',1,6),('IMPACTS',8,5),('EXPLOSION',1,8),
                     ('SHOCKWAVES',4,6),('FLAMES',1,8),('DUST',1,5),('PILLAR',1,6),
                     ('AURAS',5,6),('SPELL_ICONS',1,22),('ITEM_ICONS',1,10)])
    assert set(sprites)=={(k,i,j) for k,r,n in expected for i in range(r) for j in range(n)}
    for k,r,n in expected:
        missing=[]
        for i in range(r):
            for j in range(n):
                im,ax,ay=sprites[k,i,j]
                if im.getbbox() is None: missing.append((i,j))
                if k.endswith('ICONS'):assert im.size==(18,18)
                elif im.getbbox() is not None:assert im.getbbox()==(0,0,*im.size),(k,i,j)
                if k=='DRAGON':assert im.width<=190
        if missing:print(k,'empty',len(missing),missing[:4])
    print(len(sprites),'frames',len(expected),'groups')
    print('Box ranges for actor/weapon layers:')
    for g,r,n in expected[:3]:
        for i in range(r):
            group=[sprites[g,i,j] for j in range(n)]
            print(g,i,(-max(x for im,x,y in group),-max(y for im,x,y in group)),
                  (max(im.width-x for im,x,y in group),max(im.height-y for im,x,y in group)))
    sizes=eval(re.search(r'SHEET_SIZES: .*? = (.*);',table)[1],{'__builtins__':{}})
    for name,size in zip(('characters','dragon','environment','effects'),sizes):
        atlas=Image.open('apps/client/assets/atlas/'+name+'.png')
        assert atlas.size==size and size[0]==2048 and size[1]<=4096
        print(name,size, len(atlas.getcolors(100000)), 'rgba colors')
if __name__=='__main__':
    scene()
    compare()
    for i in range(5):
        poses(0,i,0,'p'+str(i))
