use crate::helpers::*;
use crate::ids::GRISHNAKH_BRASH_INSTIGATOR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::TargetSpec;

// Grishnákh, Brash Instigator: When Grishnákh enters, amass Orcs 2. When you do, until end of turn, gain control of target nonlegendary creature an opponent controls with power less than or equal to the amassed Army's power. Untap that creature. It gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GRISHNAKH_BRASH_INSTIGATOR, "Grishnákh, Brash Instigator", "{2}{R}", &["Goblin", "Soldier"], 1, 1)
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::amass_you("Orc", 2).named("army"),
            // Rules 603.12 / 701.47b: amassing always happens.
            Effect::ReflexiveTrigger {
                targets: vec![TargetSpec::object(
                    opponents_creature()
                        .not_supertype(Supertype::Legendary)
                        .max_power_amount(Amount::Quantity {
                            of: Objects::named("army"),
                            what: Quantity::Power,
                        }),
                )],
                effect: Box::new(Effect::seq(vec![
                    Effect::GainControl {
                        what: Objects::Target(0),
                        player: PlayerRef::Controller,
                        until_end_of_turn: true,
                    },
                    Effect::Untap(Objects::Target(0)),
                    Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
                ])),
            },
        ]))
        .with_text("When Grishnákh enters, amass Orcs 2. When you do, until end of turn, gain control of target nonlegendary creature an opponent controls with power less than or equal to the amassed Army's power. Untap that creature. It gains haste until end of turn."),
    )
}
