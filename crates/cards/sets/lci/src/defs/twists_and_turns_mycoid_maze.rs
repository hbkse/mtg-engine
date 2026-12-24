use crate::helpers::*;
use crate::ids::TWISTS_AND_TURNS_MYCOID_MAZE;
use mtg_engine_core::ability::{Ability, Cost, Instead, ProposedEvent, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Twists and Turns: If a creature you control would explore, instead you scry 1, then that creature explores.
// When this enchantment enters, target creature you control explores.
// When a land you control enters, if you control seven or more lands, transform this enchantment.
// // Mycoid Maze: (Transforms from Twists and Turns.)
// {T}: Add {G}.
// {3}{G}, {T}: Look at the top four cards of your library. You may reveal a creature card from among them and put that card into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    let land = || ObjectFilter::permanent().with_type(CardType::Land);
    CardDefinition::enchantment(TWISTS_AND_TURNS_MYCOID_MAZE, "Twists and Turns", "{G}")
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::Explore {
                what: ObjectFilter::creature().you_control(),
            },
            instead: Instead::EffectThenEvent(Box::new(Effect::scry(1))),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().you_control()],
                Effect::explores(Objects::Target(0)),
            )
            .with_text("When this enchantment enters, target creature you control explores."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::enters(land().you_control()),
                control_at_least(land(), 7),
                vec![],
                Effect::Transform(Objects::This),
            )
            .with_text("When a land you control enters, if you control seven or more lands, transform this enchantment."),
        )
        .with_back_face(
            CardDefinition::land(TWISTS_AND_TURNS_MYCOID_MAZE, "Mycoid Maze")
                .with_subtypes(&["Cave"])
                .with_ability(Ability::tap_for_mana(ManaType::Green))
                .with_ability(
                    Ability::activated(
                        vec![mana("{3}{G}"), Cost::Tap],
                        vec![],
                        Effect::ChooseCards {
                            chooser: PlayerRef::Controller,
                            from: CardSource::TopOfLibrary(4),
                            filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                            min: 0,
                            max: 1,
                            destination: CardDestination::Hand,
                            rest: RestDestination::BottomOfLibraryRandomOrder,
                            together: vec![],
                        },
                    )
                    .with_text("{3}{G}, {T}: Look at the top four cards of your library. You may reveal a creature card from among them and put that card into your hand. Put the rest on the bottom of your library in a random order."),
                ),
        )
}
