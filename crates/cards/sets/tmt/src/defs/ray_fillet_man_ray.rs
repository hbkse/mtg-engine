use crate::helpers::*;
use crate::ids::RAY_FILLET_MAN_RAY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::object::CounterKind;

// Ray Fillet, Man Ray: Flying
// When Ray Fillet enters, create a Mutagen token. (It's an artifact with "{1}, {T}, Sacrifice this token: Put a +1/+1 counter on target creature. Activate only as a sorcery.")
// {2}, Remove a +1/+1 counter from a creature you control: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAY_FILLET_MAN_RAY,
        "Ray Fillet, Man Ray",
        "{3}{U}",
        &["Fish", "Mutant"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::create_tokens(token("tmt", token_ids::MUTAGEN), 1),
        )
        .with_text("When Ray Fillet enters, create a Mutagen token."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}"),
                Cost::remove_counters_from(creatures_you_control(), CounterKind::PlusOnePlusOne, 1),
            ],
            vec![],
            Effect::draw(1),
        )
        .with_text("{2}, Remove a +1/+1 counter from a creature you control: Draw a card."),
    )
}
