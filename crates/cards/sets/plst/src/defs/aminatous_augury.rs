use crate::helpers::*;
use crate::ids::AMINATOUS_AUGURY;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Aminatou's Augury: Exile the top eight cards of your library. You may put a land card from among them onto the battlefield. Until end of turn, for each nonland card type, you may cast a spell of that type from among the exiled cards without paying its mana cost.
pub fn card() -> CardDefinition {
    let exiled = || ObjectFilter::card_in_exile().among(Objects::named("exiled"));
    CardDefinition::sorcery(AMINATOUS_AUGURY, "Aminatou's Augury", "{6}{U}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::exile(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(8)),
            })
            .named("exiled"),
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: exiled().with_type(CardType::Land),
                count: Amount::Fixed(1),
                add_to_chosen: false,
                per_type: false,
                up_to: true,
                together: vec![],
            }
            .named("land"),
            Effect::PutOntoBattlefield {
                what: Objects::named("land"),
                owner_controls: false,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: None,
            },
            Effect::MayPlay {
                what: Objects::Matching(exiled()),
                choose: None,
                until: PlayUntil::EndOfTurn,
                free: true,
                cast_only: true,
                terms: PlayTerms {
                    // Rule 300.1: every card type but land.
                    one_of_each_type: vec![
                        CardType::Artifact,
                        CardType::Battle,
                        CardType::Creature,
                        CardType::Enchantment,
                        CardType::Instant,
                        CardType::Kindred,
                        CardType::Planeswalker,
                        CardType::Sorcery,
                    ],
                    ..Default::default()
                },
            },
        ]),
    )
}
