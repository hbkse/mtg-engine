use crate::helpers::*;
use crate::ids::ROSNAKHT_HEIR_OF_ROHGAHH;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Rosnakht, Heir of Rohgahh: Battle cry (Whenever this creature attacks, each other attacking creature gets +1/+0 until end of turn.)
// Heroic — Whenever you cast a spell that targets Rosnakht, create a 0/1 red Kobold creature token named Kobolds of Kher Keep.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ROSNAKHT_HEIR_OF_ROHGAHH,
        "Rosnakht, Heir of Rohgahh",
        "{R}",
        &["Kobold", "Warrior"],
        0,
        1,
    )
    .legendary()
    .with_ability(Ability::battle_cry())
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().targeting_source()),
            vec![],
            Effect::create_tokens(token("dmu", token_ids::KOBOLDS_OF_KHER_KEEP), 1),
        )
        .with_text("Heroic — Whenever you cast a spell that targets Rosnakht, create a 0/1 red Kobold creature token named Kobolds of Kher Keep."),
    )
}
