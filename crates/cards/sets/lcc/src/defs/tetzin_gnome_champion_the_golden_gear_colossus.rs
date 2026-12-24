use crate::helpers::*;
use crate::ids::TETZIN_GNOME_CHAMPION_THE_GOLDEN_GEAR_COLOSSUS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::mechanics::craft;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Tetzin, Gnome Champion: Whenever Tetzin or another double-faced artifact you control enters, mill three cards. You may put an artifact card from among them into your hand.
// Craft with six artifacts {4} ({4}, Exile this artifact, Exile the six from among other permanents you control and/or cards from your graveyard: Return this card transformed under its owner's control. Craft only as a sorcery.)
// // The Golden-Gear Colossus: Vigilance, trample
// Whenever The Golden-Gear Colossus enters or attacks, transform up to one other target double-faced artifact you control. Create two 1/1 colorless Gnome artifact creature tokens.
pub fn card() -> CardDefinition {
    let other_double_faced = || artifact().double_faced().you_control().other();
    CardDefinition::creature(
        TETZIN_GNOME_CHAMPION_THE_GOLDEN_GEAR_COLOSSUS,
        "Tetzin, Gnome Champion",
        "{U}{R}{W}",
        &["Gnome"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .any_of(vec![ObjectFilter::attached_self(), other_double_faced()]),
            ),
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(3),
                }
                .named("milled"),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Those(Objects::named("milled")),
                    filter: ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ]),
        )
        .with_text("Whenever Tetzin or another double-faced artifact you control enters, mill three cards. You may put an artifact card from among them into your hand."),
    )
    .with_ability(Ability::craft(
        "six artifacts",
        ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact),
        craft::exactly(6),
        "{4}",
    ))
    .with_back_face(
        CardDefinition::creature(
            TETZIN_GNOME_CHAMPION_THE_GOLDEN_GEAR_COLOSSUS,
            "The Golden-Gear Colossus",
            "",
            &["Gnome"],
            6,
            6,
        )
        .also_type(CardType::Artifact)
        .legendary()
        .with_color_indicator(&[Color::White, Color::Blue, Color::Red])
        .with_keywords(&[Vigilance, Trample])
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
                vec![TargetSpec::object(other_double_faced()).optional()],
                Effect::seq(vec![
                    Effect::Transform(Objects::Target(0)),
                    Effect::create_tokens(token("lci", token_ids::GNOME), 2),
                ]),
            )
            .with_text("Whenever The Golden-Gear Colossus enters or attacks, transform up to one other target double-faced artifact you control. Create two 1/1 colorless Gnome artifact creature tokens."),
        ),
    )
}
