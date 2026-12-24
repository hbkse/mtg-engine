use crate::helpers::*;
use crate::ids::LILIANA_THE_NECROMANCER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType::Creature};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Liliana, the Necromancer: +1: Target player loses 2 life.
// −1: Return target creature card from your graveyard to your hand.
// −7: Destroy up to two target creatures. Put up to two creature cards from graveyards onto the battlefield under your control.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        LILIANA_THE_NECROMANCER,
        "Liliana, the Necromancer",
        "{3}{B}{B}",
        "Liliana",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(1, vec![TargetSpec::player()], lose(2, PlayerRef::Target(0)))
            .with_text("+1: Target player loses 2 life."),
    )
    .with_ability(
        Ability::loyalty(
            -1,
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("−1: Return target creature card from your graveyard to your hand."),
    )
    .with_ability(
        Ability::loyalty(
            -7,
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            // Rule 608.2c: in order, so a creature just destroyed may be
            // put back.
            Effect::seq(vec![
                Effect::Destroy(Objects::EachTarget),
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_graveyard().with_type(Creature),
                    count: Amount::Fixed(2),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }.named("chosen"),
                Effect::PutOntoBattlefield {
                    what: Objects::named("chosen"),
                    owner_controls: false,
                    tapped: false,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                },
            ]),
        )
        .with_text("−7: Destroy up to two target creatures. Put up to two creature cards from graveyards onto the battlefield under your control."),
    )
}
