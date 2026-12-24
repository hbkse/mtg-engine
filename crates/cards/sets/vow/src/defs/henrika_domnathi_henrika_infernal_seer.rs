use crate::helpers::*;
use crate::ids::HENRIKA_DOMNATHI_HENRIKA_INFERNAL_SEER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Henrika Domnathi: Flying
// At the beginning of combat on your turn, choose one that hasn't been chosen —
// • Each player sacrifices a creature of their choice.
// • You draw a card and you lose 1 life.
// • Transform Henrika.
// // Henrika, Infernal Seer: Flying, deathtouch, lifelink
// {1}{B}{B}: Each creature you control with flying, deathtouch, and/or lifelink gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HENRIKA_DOMNATHI_HENRIKA_INFERNAL_SEER,
        "Henrika Domnathi",
        "{2}{B}{B}",
        &["Vampire"],
        1,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered_modal(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            None,
            vec![
                (
                    vec![],
                    Effect::PlayerSacrifices {
                        // Rule 101.4: each player chooses in turn order, then all of them
                        // are sacrificed at once.
                        player: PlayerRef::EachPlayer,
                        filter: ObjectFilter::creature(),
                        count: Amount::Fixed(1),
                    },
                ),
                (
                    vec![],
                    Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
                ),
                (vec![], Effect::Transform(Objects::This)),
            ],
            true,
        )
        .with_text("At the beginning of combat on your turn, choose one that hasn't been chosen —\n• Each player sacrifices a creature of their choice.\n• You draw a card and you lose 1 life.\n• Transform Henrika."),
    )
    .with_back_face(
        CardDefinition::creature(
            HENRIKA_DOMNATHI_HENRIKA_INFERNAL_SEER,
            "Henrika, Infernal Seer",
            "",
            &["Vampire"],
            3,
            4,
        )
        .legendary()
        .with_color_indicator(&[Color::Black])
        .with_keywords(&[Keyword::Flying, Keyword::Deathtouch, Keyword::Lifelink])
        .with_ability(
            Ability::activated(
                vec![mana("{1}{B}{B}")],
                vec![],
                Effect::Pump {
                    what: Objects::Matching(creatures_you_control().any_of(vec![
                        ObjectFilter::creature().with_keyword(Keyword::Flying),
                        ObjectFilter::creature().with_keyword(Keyword::Deathtouch),
                        ObjectFilter::creature().with_keyword(Keyword::Lifelink),
                    ])),
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(0),
                },
            )
            .with_text("{1}{B}{B}: Each creature you control with flying, deathtouch, and/or lifelink gets +1/+0 until end of turn."),
        ),
    )
}
