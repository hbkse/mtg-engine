use crate::helpers::*;
use crate::ids::GRIM_LAVAMANCER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Grim Lavamancer: {R}, {T}, Exile two cards from your graveyard: This
// creature deals 2 damage to any target.
pub fn card() -> CardDefinition {
    // Rules 118.3 / 602.2b: two costs, two different cards.
    let exile = || Cost::ExileMatching(ObjectFilter::card_in_graveyard().you_own());
    CardDefinition::creature(
        GRIM_LAVAMANCER,
        "Grim Lavamancer",
        "{R}",
        &["Human", "Wizard"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::Tap, exile(), exile()],
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
        .with_text("{R}, {T}, Exile two cards from your graveyard: This creature deals 2 damage to any target."),
    )
}
