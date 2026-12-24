use crate::helpers::*;
use crate::ids::THE_KAMI_WAR_O_KAGACHI_MADE_MANIFEST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Kami War: (As this Saga enters and after your draw step, add a lore counter.)
// I — Exile target nonland permanent an opponent controls.
// II — Return up to one other target nonland permanent to its owner's hand. Then each opponent discards a card.
// III — Exile this Saga, then return it to the battlefield transformed under your control.
// // O-Kagachi Made Manifest: O-Kagachi Made Manifest is all colors.
// Flying, trample
// Whenever this creature attacks, defending player chooses a nonland card in your graveyard. Return that card to your hand. This creature gets +X/+0 until end of turn, where X is the mana value of that card.
pub fn card() -> CardDefinition {
    CardDefinition::saga(
        THE_KAMI_WAR_O_KAGACHI_MADE_MANIFEST,
        "The Kami War",
        "{1}{W}{U}{B}{R}{G}",
    )
    .with_ability(
        Ability::chapter(
            &[1],
            vec![TargetSpec::object(nonland_permanent().opponent_controls())],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("I — Exile target nonland permanent an opponent controls."),
    )
    .with_ability(
        Ability::chapter(
            &[2],
            vec![TargetSpec::object(nonland_permanent().other()).optional()],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Target(0)),
                discard_for(1, PlayerRef::EachOpponent),
            ]),
        )
        .with_text("II — Return up to one other target nonland permanent to its owner's hand. Then each opponent discards a card."),
    )
    .with_ability(
        // Rule 712.11a: it returns with its back face up.
        Ability::chapter(
            &[3],
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::This).named("exiled"),
                Effect::PutOntoBattlefieldTransformed(Objects::named("exiled")),
            ]),
        )
        .with_text("III — Exile this Saga, then return it to the battlefield transformed under your control."),
    )
    .with_back_face(
        CardDefinition::creature(
            THE_KAMI_WAR_O_KAGACHI_MADE_MANIFEST,
            "O-Kagachi Made Manifest",
            "",
            &["Dragon", "Spirit"],
            6,
            6,
        )
        .also_type(CardType::Enchantment)
        // Rule 105.2c: "is all colors", a characteristic-defining ability
        // of its own (604.3); here the colour indicator.
        .with_color_indicator(&[
            Color::White,
            Color::Blue,
            Color::Black,
            Color::Red,
            Color::Green,
        ])
        .with_keywords(&[Keyword::Flying, Keyword::Trample])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::seq(vec![
                    Effect::ChooseObjects {
                        chooser: PlayerRef::DefendingPlayer,
                        filter: ObjectFilter::card_in_graveyard()
                            .not_type(CardType::Land)
                            .you_control(),
                        count: Amount::Fixed(1),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: false,
                        together: vec![],
                    }.named("chosen"),
                    // X is the card's mana value; it is the same in the
                    // graveyard and in hand.
                    Effect::Pump {
                        what: Objects::This,
                        power: Amount::Aggregate {
                            over: Objects::named("chosen"),
                            what: Aggregate::TotalManaValue,
                        },
                        toughness: Amount::Fixed(0),
                    },
                    Effect::ReturnToHand(Objects::named("chosen")),
                ]),
            )
            .with_text("Whenever this creature attacks, defending player chooses a nonland card in your graveyard. Return that card to your hand. This creature gets +X/+0 until end of turn, where X is the mana value of that card."),
        ),
    )
}
