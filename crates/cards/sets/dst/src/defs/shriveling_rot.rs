use crate::ids::SHRIVELING_ROT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::Quantity;
use mtg_engine_core::effect::That;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Shriveling Rot: Choose one —
// • Until end of turn, whenever a creature is dealt damage, destroy it.
// • Until end of turn, whenever a creature dies, that creature's controller loses life equal to its toughness.
// Entwine {2}{B} (Choose both if you pay the entwine cost.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SHRIVELING_ROT, "Shriveling Rot", "{2}{B}{B}")
        .with_ability(Ability::entwine("{2}{B}"))
        .modal(vec![
            (
                vec![],
                Effect::delayed(
                    DelayedAt::WheneverThisTurn(Box::new(Trigger::dealt_damage(
                        ObjectFilter::creature(),
                    ))),
                    Effect::Destroy(Objects::Triggering),
                ),
            ),
            (
                vec![],
                Effect::delayed(
                    DelayedAt::WheneverThisTurn(Box::new(Trigger::dies(ObjectFilter::creature()))),
                    Effect::LoseLife {
                        player: PlayerRef::ControllerOf(That::Triggering),
                        amount: Amount::Quantity {
                            of: Objects::Triggering,
                            what: Quantity::Toughness,
                        },
                    },
                ),
            ),
        ])
}
