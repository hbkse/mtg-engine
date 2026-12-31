use crate::helpers::*;
use crate::ids::JERREN_CORRUPTED_BISHOP_ORMENDAHL_THE_CORRUPTER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Jerren, Corrupted Bishop: Whenever Jerren enters or another nontoken Human you control dies, you lose 1 life and create a 1/1 white Human creature token.
// {2}: Target Human you control gains lifelink until end of turn.
// At the beginning of your end step, if you have exactly 13 life, you may pay {4}{B}{B}. If you do, transform Jerren.
// // Ormendahl, the Corrupter: Flying, trample, lifelink
// Sacrifice another creature: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JERREN_CORRUPTED_BISHOP_ORMENDAHL_THE_CORRUPTER,
        "Jerren, Corrupted Bishop",
        "{2}{B}",
        &["Human", "Cleric"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_enters(),
                Trigger::dies(ObjectFilter::permanent().you_control().subtype("Human").token(false).other()),
            ]),
            vec![],
            Effect::seq(vec![
                Effect::LoseLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Fixed(1),
                },
                Effect::create_tokens(token("mid", token_ids::HUMAN_1_1_WHITE), 1),
            ]),
        )
        .with_text("Whenever Jerren enters or another nontoken Human you control dies, you lose 1 life and create a 1/1 white Human creature token."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![TargetSpec::object(ObjectFilter::permanent().you_control().subtype("Human"))],
            Effect::gain_keyword(Objects::Target(0), Keyword::Lifelink),
        )
        .with_text("{2}: Target Human you control gains lifelink until end of turn."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::AmountEquals {
                amount: Amount::LifeOf(PlayerRef::Controller),
                n: 13,
            },
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{4}{B}{B}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::Transform(Objects::This))),
                otherwise: None,
            },
        )
        .with_text("At the beginning of your end step, if you have exactly 13 life, you may pay {4}{B}{B}. If you do, transform Jerren."),
    )
    .with_back_face(
        CardDefinition::creature(
            JERREN_CORRUPTED_BISHOP_ORMENDAHL_THE_CORRUPTER,
            "Ormendahl, the Corrupter",
            "",
            &["Demon"],
            6,
            6,
        )
        .legendary()
        .with_color_indicator(&[Color::Black])
        .with_keywords(&[Keyword::Flying, Keyword::Trample, Keyword::Lifelink])
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeMatching(creatures_you_control().other())],
                vec![],
                Effect::draw(1),
            )
            .with_text("Sacrifice another creature: Draw a card."),
        ),
    )
}
