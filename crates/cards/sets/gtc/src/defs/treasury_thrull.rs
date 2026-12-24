use crate::ids::TREASURY_THRULL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Treasury Thrull: Extort (Whenever you cast a spell, you may pay {W/B}. If you do, each opponent loses 1 life and you gain that much life.)
// Whenever this creature attacks, you may return target artifact, creature, or enchantment card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TREASURY_THRULL, "Treasury Thrull", "{4}{W}{B}", &["Thrull"], 4, 4)
        .with_ability(Ability::extort())
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .any_type(&[CardType::Artifact, CardType::Creature, CardType::Enchantment])
                        .you_own(),
                )],
                Effect::Optional {
                    effect: Box::new(Effect::ReturnToHand(Objects::Target(0))),
                },
            )
            .with_text("Whenever this creature attacks, you may return target artifact, creature, or enchantment card from your graveyard to your hand."),
        )
}
