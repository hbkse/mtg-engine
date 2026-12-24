use crate::helpers::*;
use crate::ids::NIN_THE_PAIN_ARTIST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Nin, the Pain Artist: {X}{U}{R}, {T}: Nin deals X damage to target creature. That creature's controller draws X cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NIN_THE_PAIN_ARTIST, "Nin, the Pain Artist", "{U}{R}", &["Vedalken", "Wizard"], 1, 1)
        .legendary()
        .with_ability(
            Ability::activated(
                vec![mana("{X}{U}{R}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(0),
                        amount: Amount::X,
                    },
                    Effect::DrawCards {
                        player: PlayerRef::ControllerOfTarget(0),
                        count: Amount::X,
                    },
                ]),
            )
            .with_text("{X}{U}{R}, {T}: Nin deals X damage to target creature. That creature's controller draws X cards."),
        )
}
