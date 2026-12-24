use crate::ids::ELEKTRA_FEMME_FATALE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Elektra, Femme Fatale: When Elektra enters, you may have her deal 2 damage to you. When you do, she deals 4 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ELEKTRA_FEMME_FATALE, "Elektra, Femme Fatale", "{3}{R}", &["Human", "Assassin", "Hero"], 3, 2)
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::seq(vec![
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Controller),
                    amount: Amount::Fixed(2),
                },
                // Rules 118.12 / 603.12: a reflexive trigger, whatever became
                // of the damage.
                Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::creature()],
                    effect: Box::new(Effect::damage(4, 0)),
                },
            ])),
        })
        .with_text("When Elektra enters, you may have her deal 2 damage to you. When you do, she deals 4 damage to target creature."),
    )
}
