#include <vector>
#include <string>
#include <map>
#include <iostream>

// カタカナ -> int に
std::vector<int> katakana_to_int(std::string katakana_word) {

    static std::string kana = "アイウエオカキクケコサシスセソタチツテトナニヌネノハヒフヘホマミムメモヤユヨラリルレロワヲンガギグゲゴザジズゼゾダヂヅデドバビブベボパピプペポッャュョーァィゥェォ";

    std::map<std::string, int> katakanaMap;
    for (int i = 0; i < kana.size(); i+=3) {
        std::string tmp = "";
        for (int j = 0; j < 3; j++) {
            tmp += kana[i + j];
        }
        katakanaMap[tmp] = i / 3 + 1;
    }

    std::vector<int> kana_int;
    for (int i = 0; i < katakana_word.size() / 3; i ++) {
        std::string tmp = "";
        for (int j = 0; j < 3; j++) {
            tmp += katakana_word[i * 3 + j];
        }
        kana_int.push_back(katakanaMap[tmp]);
    }

    return kana_int;

}

// int -> カタカナに
std::string int_to_katakana(const std::vector<int> &katakana_int) {
    
    static std::string kana = "アイウエオカキクケコサシスセソタチツテトナニヌネノハヒフヘホマミムメモヤユヨラリルレロワヲンガギグゲゴザジズゼゾダヂヅデドバビブベボパピプペポッャュョーァィゥェォ";

    std::string katakana_word = "";
    for (int i = 0; i < katakana_int.size(); i++) {
        std::string tmp = kana.substr((katakana_int[i] - 1) * 3, 3);
        katakana_word += tmp;
    }
    
    return katakana_word;

}