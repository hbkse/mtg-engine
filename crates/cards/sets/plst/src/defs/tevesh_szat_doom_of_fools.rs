use crate::helpers::*;
use crate::ids::TEVESH_SZAT_DOOM_OF_FOOLS;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Tevesh Szat, Doom of Fools: +2: Create two 0/1 black Thrull creature tokens.
// +1: You may sacrifice another creature or planeswalker. If you do, draw two cards, then draw another card if the sacrificed permanent was a commander.
// −10: Gain control of all commanders. Put all commanders from the command zone onto the battlefield under your control.
// Tevesh Szat, Doom of Fools can be your commander.
// Partner
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        TEVESH_SZAT_DOOM_OF_FOOLS,
        "Tevesh Szat, Doom of Fools",
        "{4}{B}",
        "Szat",
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Partner])
    .with_ability(
        Ability::loyalty(
            2,
            vec![],
            Effect::create_tokens(token("cmr", token_ids::THRULL_0_1_BLACK), 2),
        )
        .with_text("+2: Create two 0/1 black Thrull creature tokens."),
    )
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: creature_or_planeswalker().you_control().other(),
                },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::draw(2),
                    // Rule 903.3: a card keeps the designation in every zone.
                    Effect::when(
                        Condition::Matches {
                            what: Objects::named("paid"),
                            filter: ObjectFilter::in_zone(FilterZone::Any).commander(),
                        },
                        Effect::draw(1),
                    ),
                ]))),
                otherwise: None,
            },
        )
        .with_text("+1: You may sacrifice another creature or planeswalker. If you do, draw two cards, then draw another card if the sacrificed permanent was a commander."),
    )
    .with_ability(
        Ability::loyalty(
            -10,
            vec![],
            Effect::seq(vec![
                Effect::GainControl {
                    what: Objects::Matching(ObjectFilter::permanent().commander()),
                    player: PlayerRef::Controller,
                    until_end_of_turn: false,
                },
                Effect::PutOntoBattlefield {
                    what: Objects::Matching(ObjectFilter::in_zone(FilterZone::Command).commander()),
                    owner_controls: false,
                    tapped: false,
                    counters: vec![],
                    under: Some(PlayerRef::Controller),
                    attached_to: None,
                },
            ]),
        )
        .with_text("−10: Gain control of all commanders. Put all commanders from the command zone onto the battlefield under your control."),
    )
}
