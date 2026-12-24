use crate::ids::CANOPY_STALKER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Canopy Stalker: This creature must be blocked if able.
// When this creature dies, you gain 1 life for each creature that died this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CANOPY_STALKER, "Canopy Stalker", "{3}{G}", &["Cat"], 4, 2)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::must_be_blocked_if_able(),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                vec![],
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::creatures_died_this_turn(),
                },
            )
            .with_text(
                "When this creature dies, you gain 1 life for each creature that died this turn.",
            ),
        )
}
