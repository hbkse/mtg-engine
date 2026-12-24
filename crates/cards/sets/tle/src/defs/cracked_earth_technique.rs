use crate::helpers::*;
use crate::ids::CRACKED_EARTH_TECHNIQUE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Cracked Earth Technique: Earthbend 3, then earthbend 3. You gain 3 life. (To earthbend 3, target land you control becomes a 0/0 creature with haste that's still a land. Put three +1/+1 counters on it. When it dies or is exiled, return it to the battlefield tapped.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CRACKED_EARTH_TECHNIQUE, "Cracked Earth Technique", "{4}{G}")
        .with_subtypes(&["Lesson"])
        .spell(
            // Rule 115.3 and the card's ruling: each "earthbend 3" has a target of
            // its own, which may be the same land.
            vec![
                land_you_control().separate_word(),
                land_you_control().separate_word(),
            ],
            Effect::seq(vec![
                Effect::earthbend(0, 3),
                Effect::earthbend(1, 3),
                Effect::gain_life(3),
            ]),
        )
}
