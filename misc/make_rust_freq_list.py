from mido import MidiFile
# python make_rust_freq_list.py

file_name = "./multi_channel_midi_test_1.mid"

note_numbers = []
note_start = []
note_end = []

time_elapsed_seconds = 0

max_len = 0

mutex_has_note_on = False
mutex_has_note_on_hash = {
    -1:{
        # mutex active
        "status":True,
        # Note on
        "note_on":[],
        # Note off
        "note_off":[],
        # Note Value
        "note_value":[]
    }
}

mid = MidiFile(file_name,clip=True)
max_i = 0

 
for i in mid.play():

    
    
    if time_elapsed_seconds >= 999:
        break

    message = i.dict()
    channel = message.get("channel")


    mut_status = False

    # if the mutex dictionary doesnt have the current channel 
    if mutex_has_note_on_hash.get(channel) == None:
        # push it to the dict
        mutex_has_note_on_hash[channel] = {
            # mutex active
            "status":True,
            # Note on
            "note_on":[],
            # Note off
            "note_off":[],
            # Note Value
            "note_value":[]
        }
    else:
        # set the status
        mut_status = mutex_has_note_on_hash[channel]["status"]

    
    print(message)


    if message.get("type") == "note_on" and not mut_status:
        # make sure two notes arent playing at the same time
        mutex_has_note_on_hash[channel]["status"] = True
        time_elapsed_seconds+=message.get("time")

        mutex_has_note_on_hash[channel]["note_on"].append(int(str(time_elapsed_seconds * 1000).split(".")[0]))
        mutex_has_note_on_hash[channel]["note_value"].append(message.get("note"))
        
    elif message.get("type") == "note_off" and mut_status:
        mutex_has_note_on_hash[channel]["status"] = False
        time_elapsed_seconds += message.get("time")

        if len(mutex_has_note_on_hash[channel]["note_off"]) != 0:
            max_i = max(max_i,mutex_has_note_on_hash[channel]["note_off"][-1])
        mutex_has_note_on_hash[channel]["note_off"].append(int(str(time_elapsed_seconds * 1000).split(".")[0]))
    else:
        # I dont know what other messages would show up but i guess I should just fafo
        # time_elapsed_seconds += message.get("time")
        continue
    

for v in mutex_has_note_on_hash.values():
    max_len = max(max_len,len(v["note_on"]))

# verify
if len(note_start) != len(note_end):
    print("Bad note_start length. Did not write result")
else:
    print_value = []

    print(mutex_has_note_on_hash)

    k = 1

    

    for v in mutex_has_note_on_hash.values():
        # example hash
        note_len = len(v["note_on"])

        if note_len == 0:
            continue

        temp = []

        size_difference = max_len - len(v["note_on"])

        temp.append(f"const NOTE_ON_MS_c{k}:[u32;{max_len}] = " + str(v["note_on"].extend([0] * size_difference)) + ";")
        temp.append(f"const NOTE_OFF_MS_c{k}:[u32;{max_len+1}] = " + str(v["note_off"].extend([0] * size_difference)) + ";")
        temp.append(f"const NOTE_NUM_c{k}:[u32;{max_len}] = " + str(v["note_value"].extend([0] * size_difference)) + ";")

        print_value.append("\r\n".join(temp))
        print_value.append("\r\n")
        
        k+=1
    

    print_value.append(f"\r\n")
    print_value.append(f"let max_i = {max_i};")

    print_value.append("""
        \rlet mut time_elapsed = 0;
        
    """)

    k = 1

    for i in mutex_has_note_on_hash.values():
        print_value.append(f"\r\rlet mut ptr_c{k} = 0;\n ")
        print_value.append(f"\rlet note_on_len_c{k} = NOTE_ON_MS_c{k};\n")
        k+=1

    print_value.append(
        "while max_i > time_elapsed && panic!(\"fill max note_on value\") > ptr {\n\t" 
    )
    
    k = 1

    for i in mutex_has_note_on_hash.values():
        print_value.append(f"""
if time_elapsed == NOTE_ON_MS_c{k}[ptr_c{k}] 
""" + "{\n")
        print_value.append("\t\t")
        print_value.append(f"""
let duration_ms = NOTE_OFF_MS_c{k}[ptr_c{k}] - NOTE_ON_MS_c{k}[ptr_c{k}];
let duration_us = NOTE_OFF_MS_c{k}[ptr_c{k}] - NOTE_ON_MS_c{k}[ptr_c{k}];
speaker_c{k}.play_midi_note(timer, NOTE_NUM_c{k}[c][ptr_c{k}], duration_us/2, as u32) 

""")


    with open(f"{file_name.replace(".mid","")}.rs","w") as f:
        f.write(f"""
    """.join(print_value))