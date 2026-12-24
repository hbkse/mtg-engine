use crate::ids::SPHINX_AMBASSADOR;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, Predicate, SourceRelation};

// Sphinx Ambassador: Flying
// Whenever this creature deals combat damage to a player, search that player's library for a card, then that player chooses a card name. If you searched for a creature card that doesn't have that name, you may put it onto the battlefield under your control. Then that player shuffles.
pub fn card() -> CardDefinition {
    let that_player = PlayerRef::Triggering;
    CardDefinition::creature(
        SPHINX_AMBASSADOR,
        "Sphinx Ambassador",
        "{5}{U}{U}",
        &["Sphinx"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::seq(vec![
                // Rule 701.23a: a card, found where it is (it stays there,
                // chosen, until it's put onto the battlefield or shuffled).
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::LibraryOf(that_player),
                    filter: ObjectFilter::card_in_library(),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Stay,
                    rest: RestDestination::Stay,
                    together: vec![],
                }.named("found"),
                // Rules 201.4 / 608.2d: that player names a card.
                Effect::ChosenBy {
                    chooser: that_player,
                    effect: Box::new(Effect::ChooseCardName(EnterChoiceKind::CardName)),
                },
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("found"),
                        filter: ObjectFilter::card_in_library()
                            .with(Predicate::Type(vec![CardType::Creature]))
                            .with(Predicate::Not(Box::new(Predicate::Source(
                                SourceRelation::ChosenName,
                            )))),
                    },
                    Effect::Optional {
                        effect: Box::new(Effect::PutOntoBattlefield {
                            what: Objects::named("found"),
                            owner_controls: false,
                            under: None,
                            attached_to: None,
                            tapped: false,
                            counters: vec![],
                        }),
                    },
                ),
                Effect::Shuffle {
                    player: that_player,
                },
            ]),
        )
        .with_text("Whenever this creature deals combat damage to a player, search that player's library for a card, then that player chooses a card name. If you searched for a creature card that doesn't have that name, you may put it onto the battlefield under your control. Then that player shuffles."),
    )
}
