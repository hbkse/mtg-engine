use crate::helpers::*;
use crate::ids::KASMINA_ENIGMATIC_MENTOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, Predicate};

// Kasmina, Enigmatic Mentor: Spells your opponents cast that target a creature or planeswalker you control cost {2} more to cast.
// −2: Create a 2/2 blue Wizard creature token. Draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        KASMINA_ENIGMATIC_MENTOR,
        "Kasmina, Enigmatic Mentor",
        "{3}{U}",
        "Kasmina",
        5,
    )
    .legendary()
    // Rules 601.2f / 118.7, judged with the spell's chosen targets.
    .with_ability(Ability::Static(StaticAbility::CostIncrease {
        spells: ObjectFilter::spell()
            .with(Predicate::Controller(ControllerFilter::Opponent))
            .targeting(creature_or_planeswalker().you_control()),
        amount: 2,
    }))
    .with_ability(
        Ability::loyalty(
            -2,
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("war", token_ids::WIZARD_2_2_BLUE), 1),
                loot(),
            ]),
        )
        .with_text(
            "−2: Create a 2/2 blue Wizard creature token. Draw a card, then discard a card.",
        ),
    )
}
