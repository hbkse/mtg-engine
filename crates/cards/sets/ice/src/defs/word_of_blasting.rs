use crate::ids::WORD_OF_BLASTING;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Word of Blasting: Destroy target Wall. It can't be regenerated. Word of Blasting deals damage equal to that Wall's mana value to the Wall's controller.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WORD_OF_BLASTING, "Word of Blasting", "{1}{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().subtype("Wall"),
        )],
        Effect::seq(vec![
            Effect::destroy_no_regeneration(Objects::Target(0)),
            // Rule 608.2h: the Wall as it last existed on the battlefield.
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                amount: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::ManaValue,
                },
            },
        ]),
    )
}
