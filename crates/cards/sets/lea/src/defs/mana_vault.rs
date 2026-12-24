use crate::helpers::*;
use crate::ids::MANA_VAULT;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, Condition, DamageTo, Effect, ManaProduce, Objects, PlayerRef, ResolutionCost,
};
use mtg_engine_core::mana::ManaType::Colorless;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Mana Vault: This artifact doesn't untap during your untap step.
// At the beginning of your upkeep, you may pay {4}. If you do, untap this artifact.
// At the beginning of your draw step, if this artifact is tapped, it deals 1 damage to you.
// {T}: Add {C}{C}{C}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MANA_VAULT, "Mana Vault", "{1}")
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::DoesntUntap,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{4}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::Untap(Objects::This))),
                    otherwise: None,
                },
            )
            .with_text(
                "At the beginning of your upkeep, you may pay {4}. If you do, untap this artifact.",
            ),
        )
        .with_ability(
            // Rule 603.4: an intervening "if", checked as it triggers and
            // as it resolves.
            Ability::triggered_if(
                Trigger::step_begins(Step::Draw, Who::You),
                Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::attached_self().tapped(true),
                },
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Controller),
                    amount: Amount::Fixed(1),
                },
            )
            .with_text("At the beginning of your draw step, if this artifact is tapped, it deals 1 damage to you."),
        )
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::Fixed(vec![Colorless, Colorless, Colorless])),
        ))
}
