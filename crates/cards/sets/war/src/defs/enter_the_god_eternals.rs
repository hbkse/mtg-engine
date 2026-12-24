use crate::ids::ENTER_THE_GOD_ETERNALS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Enter the God-Eternals: Enter the God-Eternals deals 4 damage to target creature and you gain life equal to the damage dealt this way. Target player mills four cards. Amass Zombies 4.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        ENTER_THE_GOD_ETERNALS,
        "Enter the God-Eternals",
        "{2}{U}{U}{B}",
    )
    .spell(
        vec![TargetSpec::creature(), TargetSpec::player()],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Fixed(4),
            }
            .named("damaged"),
            // Rule 120.3: the damage actually dealt.
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::named("damaged"),
            },
            Effect::Mill {
                player: PlayerRef::Target(1),
                count: Amount::Fixed(4),
            },
            Effect::amass_you("Zombie", 4),
        ]),
    )
}
