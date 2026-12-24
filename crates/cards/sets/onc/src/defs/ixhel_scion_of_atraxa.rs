use crate::helpers::*;
use crate::ids::IXHEL_SCION_OF_ATRAXA;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, Condition, Effect, Objects, PlayTerms, PlayUntil, PlayerRef,
};

// Ixhel, Scion of Atraxa: Flying, vigilance, toxic 2
// Corrupted — At the beginning of your end step, each opponent who has three or more poison counters exiles the top card of their library face down. You may look at and play those cards for as long as they remain exiled, and you may spend mana as though it were mana of any color to cast those spells.
pub fn card() -> CardDefinition {
    CardDefinition::creature(IXHEL_SCION_OF_ATRAXA, "Ixhel, Scion of Atraxa", "{1}{W}{B}{G}", &["Phyrexian", "Angel"], 2, 5)
.legendary()
.with_keywords(&[Keyword::Flying, Keyword::Vigilance])
.with_ability(Ability::toxic(2))
.with_ability(Ability::triggered(
    Trigger::your_end_step(),
    vec![],
    Effect::ForEachPlayer {
        players: PlayerRef::EachOpponent,
        effect: Box::new(Effect::when(
            Condition::AmountAtLeast { amount: Amount::poison_counters(PlayerRef::ThatPlayer), n: 3 },
            Effect::seq(vec![
                Effect::ExileFaceDown(Objects::TopOfLibrary { of: PlayerRef::ThatPlayer, count: Box::new(Amount::Fixed(1)) }).named("exiled"),
                Effect::MayLookWhileExiled { what: Objects::named("exiled"), player: PlayerRef::Controller },
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::WhileExiled,
                    free: false,
                    cast_only: false,
                    terms: PlayTerms { any_color: true, ..Default::default() },
                },
            ]),
        )),
    },
).with_text("Corrupted — At the beginning of your end step, each opponent who has three or more poison counters exiles the top card of their library face down. You may look at and play those cards for as long as they remain exiled, and you may spend mana as though it were mana of any color to cast those spells."))
}
