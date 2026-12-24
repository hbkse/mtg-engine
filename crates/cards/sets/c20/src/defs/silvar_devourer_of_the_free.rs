use crate::helpers::*;
use crate::ids::SILVAR_DEVOURER_OF_THE_FREE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Silvar, Devourer of the Free: Partner with Trynn, Champion of Freedom (When this creature enters, target player may put Trynn into their hand from their library, then shuffle.)
// Menace
// Sacrifice a Human: Put a +1/+1 counter on Silvar. It gains indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILVAR_DEVOURER_OF_THE_FREE,
        "Silvar, Devourer of the Free",
        "{3}{B}{R}",
        &["Cat", "Nightmare"],
        4,
        2,
    )
    .legendary()
    .partner_with("Trynn, Champion of Freedom")
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent().you_control().subtype("Human"),
            )],
            vec![],
            Effect::seq(vec![
                plus_one_counter(Objects::This),
                Effect::gain_keyword(Objects::This, Keyword::Indestructible),
            ]),
        )
        .with_text("Sacrifice a Human: Put a +1/+1 counter on Silvar. It gains indestructible until end of turn."),
    )
}
