use crate::ids::WRATHFUL_RED_DRAGON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Wrathful Red Dragon: Flying
// Whenever a Dragon you control is dealt damage, it deals that much damage to any target that isn't a Dragon.
pub fn card() -> CardDefinition {
    let dragon = || ObjectFilter::permanent().subtype("Dragon");
    CardDefinition::creature(WRATHFUL_RED_DRAGON, "Wrathful Red Dragon", "{3}{R}{R}", &["Dragon"], 5, 5)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::dealt_damage(dragon().you_control()),
                vec![TargetSpec::any_other_target(dragon())],
                // "It": the Dragon that was dealt damage.
                Effect::DealDamage {
                    from: Objects::Triggering,
                    to: DamageTo::Target(0),
                    amount: Amount::EventAmount,
                },
            )
            .with_text("Whenever a Dragon you control is dealt damage, it deals that much damage to any target that isn't a Dragon."),
        )
}
