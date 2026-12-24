use crate::ids::PIAS_REVOLUTION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Pia's Revolution: Whenever a nontoken artifact is put into your graveyard from the battlefield, return that card to your hand unless target opponent has this enchantment deal 3 damage to them.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PIAS_REVOLUTION, "Pia's Revolution", "{2}{R}").with_ability(
        Ability::triggered(
            Trigger::put_into_graveyard_from(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_own()
                    .token(false),
                FilterZone::Battlefield,
            ),
            vec![TargetSpec::opponent()],
            // Rule 608.2d: the opponent chooses as it resolves.
            Effect::ChosenBy {
                chooser: PlayerRef::Target(0),
                effect: Box::new(Effect::ChoiceOf(vec![
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Players(PlayerRef::Target(0)),
                        amount: Amount::Fixed(3),
                    },
                    Effect::ReturnToHand(Objects::Triggering),
                ])),
            },
        )
        .with_text("Whenever a nontoken artifact is put into your graveyard from the battlefield, return that card to your hand unless target opponent has this enchantment deal 3 damage to them."),
    )
}
