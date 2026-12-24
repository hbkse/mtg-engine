use crate::helpers::*;
use crate::ids::GRAKK_THE_PACIFIST;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Grakk the Pacifist: Grakk can't attack or block.
// Whenever you cast an Aura spell that targets a creature an opponent controls, draw a card. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GRAKK_THE_PACIFIST, "Grakk the Pacifist", "{1}{W}", &["Orc"], 4, 3)
        .legendary()
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantAttackOrBlock,
        }))
        .with_ability(
            Ability::triggered_once_per_turn(
                Trigger::you_cast(
                    ObjectFilter::spell()
                        .subtype("Aura")
                        .targeting(opponents_creature()),
                ),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever you cast an Aura spell that targets a creature an opponent controls, draw a card. This ability triggers only once each turn."),
        )
}
