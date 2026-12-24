use crate::helpers::*;
use crate::ids::HEIR_OF_THE_WILDS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Heir of the Wilds: Deathtouch
// Ferocious — Whenever this creature attacks, if you control a creature with power 4 or greater, this creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HEIR_OF_THE_WILDS, "Heir of the Wilds", "{1}{G}", &["Human", "Warrior"], 2, 2)
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_attacks(),
            ferocious(),
            vec![],
            Effect::pump_self(1, 1),
        )
        .with_text("Ferocious — Whenever this creature attacks, if you control a creature with power 4 or greater, this creature gets +1/+1 until end of turn."),
    )
}
