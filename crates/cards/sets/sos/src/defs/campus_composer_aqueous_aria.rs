use crate::helpers::*;
use crate::ids::CAMPUS_COMPOSER_AQUEOUS_ARIA;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Campus Composer: Ward {2}
// This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
// // Aqueous Aria: Create a 3/3 blue and red Elemental creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAMPUS_COMPOSER_AQUEOUS_ARIA,
        "Campus Composer",
        "{3}{U}",
        &["Merfolk", "Bard"],
        3,
        4,
    )
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(Ability::enters_prepared())
    .with_prepare_spell(
        CardDefinition::sorcery(CAMPUS_COMPOSER_AQUEOUS_ARIA, "Aqueous Aria", "{4}{U}").spell(
            vec![],
            Effect::create_tokens(token("sos", token_ids::ELEMENTAL_3_3_BLUE_RED), 1),
        ),
    )
}
