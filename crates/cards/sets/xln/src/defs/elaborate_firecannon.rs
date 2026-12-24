use crate::helpers::*;
use crate::ids::ELABORATE_FIRECANNON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Elaborate Firecannon: This artifact doesn't untap during your untap step.
// {4}, {T}: This artifact deals 2 damage to any target.
// At the beginning of your upkeep, you may discard a card. If you do, untap this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ELABORATE_FIRECANNON, "Elaborate Firecannon", "{2}")
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::DoesntUntap,
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{4}"), Cost::Tap],
                vec![TargetSpec::any_target()],
                Effect::damage(2, 0),
            )
            .with_text("{4}, {T}: This artifact deals 2 damage to any target."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Discard { count: 1 },
                    then: Some(Box::new(Effect::Untap(Objects::This))),
                    otherwise: None,
                },
            )
            .with_text("At the beginning of your upkeep, you may discard a card. If you do, untap this artifact."),
        )
}
