use crate::helpers::*;
use crate::ids::NARSET_ENLIGHTENED_MASTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Narset, Enlightened Master: First strike, hexproof
// Whenever Narset attacks, exile the top four cards of your library. Until end of turn, you may cast noncreature spells from among those cards without paying their mana costs.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NARSET_ENLIGHTENED_MASTER, "Narset, Enlightened Master", "{3}{U}{R}{W}", &["Human", "Monk"], 3, 2)
    .legendary().with_keywords(&[Keyword::FirstStrike, Keyword::Hexproof])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary { of: PlayerRef::Controller, count: Box::new(Amount::Fixed(4)) }).named("exiled"),
                // Rule 611.2a: a permission until end of turn, with the
                // spells' normal timing (not cast while this resolves).
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: true,
                    cast_only: true,
                    terms: PlayTerms {
                        spells: Some(noncreature_spell()),
                        ..Default::default()
                    },
                },
            ]),
        )
        .with_text("Whenever Narset attacks, exile the top four cards of your library. Until end of turn, you may cast noncreature spells from among those cards without paying their mana costs."),
    )
}
