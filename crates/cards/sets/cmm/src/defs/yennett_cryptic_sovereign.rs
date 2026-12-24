use crate::helpers::*;
use crate::ids::YENNETT_CRYPTIC_SOVEREIGN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Yennett, Cryptic Sovereign: Flying, vigilance, menace
// Whenever Yennett attacks, reveal the top card of your library. You may cast it without paying its mana cost if its mana value is odd. If you don't cast it, draw a card.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::creature(YENNETT_CRYPTIC_SOVEREIGN, "Yennett, Cryptic Sovereign", "{2}{W}{U}{B}", &["Sphinx"], 3, 5)
        .legendary()
        .with_keywords(&[Keyword::Flying, Keyword::Vigilance, Keyword::Menace])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::seq(vec![
                    Effect::Reveal(top()),
                    // "If its mana value is odd": the revealed card's (rule
                    // 202.3).
                    Effect::when(
                        Condition::Matches {
                            what: top(),
                            filter: ObjectFilter::card_in_library().with(Predicate::ManaValueParity(1)),
                        },
                        Effect::CastIfAble {
                            what: top(),
                            player: PlayerRef::Controller,
                            free: true,
                            optional: true,
                            exiled_instead_of_graveyard: false,
                            cost: None,
                            any_mana: false,
                            less: 0,
                            transformed: false,
                            face_down: false,
                            spell_max_mana_value: None,
                            spells: None,
                        }
                        .named("cast"),
                    ),
                    Effect::when(
                        Condition::AmountEquals {
                            amount: Amount::named("cast"),
                            n: 0,
                        },
                        Effect::draw(1),
                    ),
                ]),
            )
            .with_text("Whenever Yennett attacks, reveal the top card of your library. You may cast it without paying its mana cost if its mana value is odd. If you don't cast it, draw a card."),
        )
}
