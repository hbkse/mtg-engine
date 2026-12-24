use crate::helpers::*;
use crate::ids::KAYA_SPIRITS_JUSTICE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Kaya, Spirits' Justice: Whenever one or more creatures you control and/or creature cards in your graveyard are put into exile, you may choose a creature card from among them. Until end of turn, target token you control becomes a copy of it, except it has flying.
// +2: Surveil 2, then exile a card from a graveyard.
// +1: Create a 1/1 white and black Spirit creature token with flying.
// −2: Exile target creature you control. For each other player, exile up to one target creature that player controls.
pub fn card() -> CardDefinition {
    // A creature you control (on the battlefield) or a creature card in your
    // graveyard going to exile: from anywhere but hand, library or stack,
    // which a creature you control or a creature card in your graveyard
    // can't come from.
    let into_exile = EventFilter::new(EventKind::ZoneChange)
        .to(FilterZone::Exile)
        .with(EventPredicate::Not(Box::new(EventPredicate::From(
            FilterZone::Hand,
        ))))
        .with(EventPredicate::Not(Box::new(EventPredicate::From(
            FilterZone::Library,
        ))))
        .with(EventPredicate::Not(Box::new(EventPredicate::From(
            FilterZone::Stack,
        ))))
        .with(EventPredicate::Not(Box::new(EventPredicate::From(
            FilterZone::Exile,
        ))))
        .object(
            ObjectFilter::in_zone(FilterZone::Any)
                .with_type(CardType::Creature)
                .you_control(),
        );
    CardDefinition::planeswalker(KAYA_SPIRITS_JUSTICE, "Kaya, Spirits' Justice", "{2}{W}{B}", "Kaya", 3)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::OneOrMore(into_exile),
                vec![TargetSpec::object(ObjectFilter::permanent().token(true).you_control())],
                Effect::seq(vec![
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::card_in_exile()
                            .among(Objects::named("them"))
                            .with_type(CardType::Creature)
                            .token(false),
                        count: mtg_engine_core::effect::Amount::Fixed(1),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }.named("chosen"),
                    Effect::BecomeCopy {
                        what: Objects::Target(0),
                        of: Objects::named("chosen"),
                        except: CopyExceptions {
                            add_abilities: vec![Ability::Keyword(Keyword::Flying)],
                            ..Default::default()
                        },
                        keep_this_ability: false,
                        until_end_of_turn: true,
                    },
                ]),
            )
            .with_text("Whenever one or more creatures you control and/or creature cards in your graveyard are put into exile, you may choose a creature card from among them. Until end of turn, target token you control becomes a copy of it, except it has flying."),
        )
        .with_ability(
            Ability::loyalty(
                2,
                vec![],
                Effect::seq(vec![
                    Effect::surveil(2),
                    Effect::choose_objects(
                        PlayerRef::Controller,
                        ObjectFilter::card_in_graveyard(),
                        1,
                    ).named("chosen"),
                    Effect::exile(Objects::named("chosen")),
                ]),
            )
            .with_text("+2: Surveil 2, then exile a card from a graveyard."),
        )
        .with_ability(
            Ability::loyalty(
                1,
                vec![],
                Effect::create_tokens(token("mkm", token_ids::SPIRIT_1_1_WHITE_BLACK), 1),
            )
            .with_text("+1: Create a 1/1 white and black Spirit creature token with flying."),
        )
        .with_ability(
            Ability::loyalty(
                -2,
                vec![
                    TargetSpec::creature().you_control(),
                    TargetSpec::creature().opponent_controls().optional(),
                ],
                // Rule 608.2c: one, then the other.
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)),
                    Effect::exile(Objects::Target(1)),
                ]),
            )
            .with_text("−2: Exile target creature you control. For each other player, exile up to one target creature that player controls."),
        )
}
