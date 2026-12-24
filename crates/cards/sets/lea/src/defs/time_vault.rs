use crate::ids::TIME_VAULT;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Time Vault: This artifact enters tapped.
// This artifact doesn't untap during your untap step.
// If you would begin your turn while this artifact is tapped, you may skip that turn instead. If you do, untap this artifact.
// {T}: Take an extra turn after this one.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TIME_VAULT, "Time Vault", "{2}")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::DoesntUntap,
        }))
        // Rules 614.10 / 614.10b.
        .with_ability(Ability::as_long_as(
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::permanent().tapped(true),
            },
            StaticAbility::MaySkipTurn {
                then: Box::new(Effect::Untap(Objects::This)),
            },
        ))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                Effect::ExtraTurn {
                    player: PlayerRef::Controller,
                    rules: vec![],
                },
            )
            .with_text("{T}: Take an extra turn after this one."),
        )
}
