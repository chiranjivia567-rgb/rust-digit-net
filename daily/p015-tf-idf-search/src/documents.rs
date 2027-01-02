//! The collection to search: short notes on everyday subjects. Several share a
//! subject, so finding the right one takes more than matching a single word.

pub struct Document {
    pub title: &'static str,
    pub body: &'static str,
}

const fn note(title: &'static str, body: &'static str) -> Document {
    Document { title, body }
}

pub const DOCUMENTS: [Document; 40] = [
    note(
        "Keeping bread fresh",
        "Bread goes stale fastest in the fridge, because the cold makes the starch turn hard. Keep a loaf in a paper bag or a bread bin for two days. After that, slice it and freeze it. Frozen slices can go straight into the toaster.",
    ),
    note(
        "A simple sourdough starter",
        "Mix flour and water in a jar and leave it somewhere warm. Feed it with fresh flour every day and throw half away. After a week it should bubble and smell sour. Wild yeast from the flour does the work, so no packet of yeast is needed.",
    ),
    note(
        "Why dough rises",
        "Yeast eats the sugar in flour and gives off gas. The gas is trapped by stretchy gluten, which forms when dough is kneaded. Warm dough rises quickly, and cold dough rises slowly but tastes better. Too much salt slows the yeast down.",
    ),
    note(
        "Cooking rice without a cooker",
        "Rinse the rice until the water runs clear. Use one and a half cups of water for each cup of rice. Bring it to the boil, cover the pot and turn the heat down low. Let the grains rest for ten minutes with the lid on.",
    ),
    note(
        "Sharpening a kitchen knife",
        "Soak the whetstone in water first. Hold the blade at a low angle and push it along the stone, as if slicing a thin layer off. Do the same on the other side. A sharp knife is safer than a blunt one, because it does not slip.",
    ),
    note(
        "Looking after a cast iron pan",
        "Wipe the pan clean while it is warm and dry it at once, or it will rust. Rub in a thin layer of oil and heat it until it smokes. Each layer of baked oil makes the surface less sticky. Do not leave it to soak.",
    ),
    note(
        "Brewing green tea",
        "Boiling water makes green tea bitter. Let the kettle stand for a few minutes first. Steep the leaves for two minutes and pour all of it out. Good leaves can be used for a second and a third cup.",
    ),
    note(
        "Storing coffee beans",
        "Air, light and heat spoil coffee. Keep the beans in a closed tin in a cupboard and grind only what you need. Ground coffee loses its smell within days. The fridge is a poor place, because beans soak up moisture and the smell of other food.",
    ),
    note(
        "Fixing a flat bicycle tyre",
        "Take the wheel off and lift the tyre over the rim with levers. Pump up the inner tube and listen for the hole. Roughen the rubber, spread the glue, wait until it is dry and press the patch on. Check the tyre for glass before putting it back.",
    ),
    note(
        "Cleaning a bicycle chain",
        "A dirty chain wears out the gears. Wipe it with a rag and some degreaser, turning the pedals backwards. Let it dry, then put one drop of oil on each link. Wipe off what is left, because extra oil only collects dust.",
    ),
    note(
        "Adjusting bicycle brakes",
        "If the lever touches the handlebar, the cable is too loose. Turn the small barrel where the cable enters the lever to tighten it. The pads should touch the rim at the same time on both sides. Replace pads when their grooves are gone.",
    ),
    note(
        "Choosing a bicycle helmet",
        "A helmet should sit level and low on the forehead. Shake your head, and it should not move. Replace it after any crash, even if no crack can be seen, because the foam inside protects only once.",
    ),
    note(
        "Making a phone battery last",
        "The screen uses the most power, so turn the brightness down. Batteries age faster when they are hot or kept completely full. Charging to about eighty percent is kinder to them. Closing apps again and again saves almost nothing.",
    ),
    note(
        "Why batteries fail in the cold",
        "The chemical reactions inside a battery slow down at low temperatures, so it gives less power. Keep a phone in an inside pocket in winter. Most of the charge comes back when the battery warms up. Never charge a frozen one.",
    ),
    note(
        "How solar panels work",
        "Light knocks electrons loose inside thin layers of silicon, and that makes a current. Panels work on cloudy days too, but give much less. They lose some power when they get hot. A battery can store the extra energy for the night.",
    ),
    note(
        "Reading an electricity bill",
        "The bill counts energy in kilowatt hours. A heater of one kilowatt running for an hour uses one of them. Part of the price is fixed, however little you use. Compare the number with the same month last year, not with last month.",
    ),
    note(
        "Choosing a strong password",
        "Length matters more than strange symbols. Four random words are hard to guess and easy to remember. Use a different password for every site and let a password manager store them. Turn on a second step for email, since it can reset all the others.",
    ),
    note(
        "Spotting a scam email",
        "Scam messages hurry you and ask for a password or money. Check the address of the sender, not only the name. Do not open a link, but type the address of the bank yourself. Real companies never ask for a code that was sent to you.",
    ),
    note(
        "Backing up photos",
        "Keep three copies of your pictures on two kinds of storage, with one of them in another building. A drive that is always plugged in can be lost with the computer. Test a copy now and then by opening a few files from it.",
    ),
    note(
        "Speeding up a slow computer",
        "Look at which programs start by themselves and turn off those you do not need. A full drive slows everything down, so delete large files. Changing an old spinning disk for a solid one helps more than anything else. More memory helps if many tabs are open.",
    ),
    note(
        "Better home wifi",
        "Put the router high up and in the middle of the home. Thick walls, metal and fish tanks weaken the signal. Microwave ovens disturb one of the two bands, so use the faster one when you are near. Restarting the router clears up many problems.",
    ),
    note(
        "Watering house plants",
        "More plants die from too much water than from too little. Push a finger into the soil and water only if it is dry. The pot needs a hole, or the roots will rot. In winter most plants rest and drink much less.",
    ),
    note(
        "Growing tomatoes in pots",
        "Use a big pot and a place with six hours of sun. Water at the roots every morning, because wet leaves catch diseases. Pinch off the side shoots so that the plant puts its strength into fruit. Tie the stem to a stick as it grows.",
    ),
    note(
        "Making compost",
        "Mix green waste such as peelings with brown waste such as dry leaves and card. Turn the heap every few weeks to let air in. If it smells bad it is too wet, so add more brown. Meat and cheese attract rats.",
    ),
    note(
        "Keeping slugs off lettuce",
        "Slugs come out at night and after rain. Water the garden in the morning so that the ground is dry by evening. Copper tape around a pot keeps them away. Frogs and hedgehogs eat slugs, so leave them a wild corner.",
    ),
    note(
        "Saving seeds for next year",
        "Let a few of the best plants go to seed. Dry the seeds on paper for two weeks and keep them in envelopes somewhere cool. Write the name and the year on each one. Old seeds can be tested on a damp towel.",
    ),
    note(
        "Learning to swim as an adult",
        "Begin in shallow water and practise breathing out with your face under. Floating comes before any stroke, and a relaxed body floats better. Short lessons twice a week beat one long one. Goggles make it much less frightening.",
    ),
    note(
        "Starting to run",
        "Walk for two minutes and run for one, and repeat that for twenty minutes. Go slowly enough to talk. Add a little each week, because tendons need longer than lungs to get stronger. Rest for a day between runs.",
    ),
    note(
        "Sleeping better",
        "Get up at the same time every day, even after a bad night. Keep the bedroom dark and cool. Coffee in the afternoon is still in the blood at bedtime. If you cannot fall asleep, get up and read until you are tired.",
    ),
    note(
        "Easing a stiff neck",
        "Sitting still for hours tightens the muscles. Raise the screen to the height of your eyes and stand up every half hour. Turn the head slowly from side to side, without forcing it. A warm towel helps. See a doctor if an arm goes numb.",
    ),
    note(
        "Treating a small burn",
        "Hold the burn under cool running water for twenty minutes. Do not use ice, butter or toothpaste. Take rings off before the skin swells. Cover it loosely with cling film, and see a doctor if it is bigger than a hand.",
    ),
    note(
        "Remembering what you study",
        "Reading a page again feels useful but does little. Close the book and try to recall it, then check. Spread the sessions over several days. Sleep after learning helps to fix it in memory. Explaining it to a friend shows what you missed.",
    ),
    note(
        "Learning new words in a language",
        "Use cards with a picture or a sentence, not only a translation. Look at hard cards every day and easy ones once a month. Say each word aloud. Twenty minutes a day beats three hours on a Sunday.",
    ),
    note(
        "Speaking in front of people",
        "Practise aloud and standing up, not in your head. Know the first two sentences by heart. Breathe out slowly before you begin. Look at one friendly face at a time. Nobody notices most of your mistakes.",
    ),
    note(
        "Packing a light suitcase",
        "Lay out everything you want to take and put a third of it back. Roll soft clothes and wear the heaviest shoes on the plane. Choose colours that go together. Liquids belong in a clear bag near the top.",
    ),
    note(
        "Getting over jet lag",
        "Daylight sets the body clock. After flying east, look for light in the morning, and after flying west, in the evening. Eat at local times from the first day. Flying west is usually easier. Short naps are fine before the afternoon.",
    ),
    note(
        "Reading a hiking map",
        "Lines that are close together mean a steep slope. Turn the map until it points the same way as the land. Count the squares to work out the distance, and add an hour for every six hundred metres of climbing. Carry paper, because a phone can die.",
    ),
    note(
        "Staying safe in a thunderstorm",
        "Count the seconds between the flash and the bang, and divide by three to get the distance in kilometres. Get off hills and out of the water. Do not stand under a lone tree. A car with a metal roof is a safe place.",
    ),
    note(
        "Why the sky is blue",
        "Air scatters blue light far more than red. So blue reaches the eye from every direction. At sunset the light crosses much more air, most of the blue is lost on the way and the sky looks red.",
    ),
    note(
        "What causes the tides",
        "The moon pulls on the sea a little more strongly on the near side of the earth than on the far side. That makes two bulges, so most coasts have two high tides a day. The sun adds to it at full and new moon.",
    ),
];
