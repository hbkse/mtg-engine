use crate::helpers::*;
use crate::ids::MIDNIGHT_ENTOURAGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Midnight Entourage: Other Aetherborn you control get +1/+1.
// Whenever this creature or another Aetherborn you control dies, you draw a card and you lose 1 life.
pub fn card() -> CardDefinition {
    let other_aetherborn = || {
        ObjectFilter::permanent()
            .subtype("Aetherborn")
            .you_control()
            .other()
    };
    CardDefinition::creature(
        MIDNIGHT_ENTOURAGE,
        "Midnight Entourage",
        "{2}{B}{B}",
        &["Aetherborn", "Rogue"],
        3,
        3,
    )
    .with_ability(Ability::anthem(other_aetherborn(), 1, 1))
    .with_ability(
        Ability::triggered(
            Trigger::dies(
                ObjectFilter::permanent().any_of(vec![
                    ObjectFilter::attached_self(),
                    other_aetherborn(),
                ]),
            ),
            vec![],
            Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
        )
        .with_text("Whenever this creature or another Aetherborn you control dies, you draw a card and you lose 1 life."),
    )
}
