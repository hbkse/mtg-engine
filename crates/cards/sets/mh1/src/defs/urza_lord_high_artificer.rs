use crate::helpers::*;
use crate::ids::URZA_LORD_HIGH_ARTIFICER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Urza, Lord High Artificer: When Urza enters, create a 0/0 colorless Construct artifact creature token with "This token gets +1/+1 for each artifact you control."
// Tap an untapped artifact you control: Add {U}.
// {5}: Shuffle your library, then exile the top card. Until end of turn, you may play that card without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(URZA_LORD_HIGH_ARTIFICER, "Urza, Lord High Artificer", "{2}{U}{U}", &["Human", "Artificer"], 1, 4)
        .legendary()
        .with_ability(
            Ability::when_enters(Effect::create_tokens(
                token("mh1", token_ids::CONSTRUCT_0_0_COLORLESS),
                1,
            ))
            .with_text("When Urza enters, create a 0/0 colorless Construct artifact creature token with \"This token gets +1/+1 for each artifact you control.\""),
        )
        .with_ability(Ability::mana_ability(
            vec![Cost::tap_matching(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control()
                    .tapped(false),
                1,
            )],
            Effect::add_mana(ManaType::Blue),
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{5}")],
                vec![],
                Effect::seq(vec![
                    Effect::Shuffle {
                        player: PlayerRef::Controller,
                    },
                    Effect::exile(Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::Fixed(1)),
                    })
                    .named("exiled"),
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::EndOfTurn,
                        free: true,
                        cast_only: false,
                        terms: PlayTerms::default(),
                    },
                ]),
            )
            .with_text("{5}: Shuffle your library, then exile the top card. Until end of turn, you may play that card without paying its mana cost."),
        )
}
