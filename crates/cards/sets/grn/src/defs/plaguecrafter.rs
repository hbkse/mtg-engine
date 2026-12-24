use crate::helpers::*;
use crate::ids::PLAGUECRAFTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};

// Plaguecrafter: When this creature enters, each player sacrifices a creature or planeswalker of their choice. Each player who can't discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PLAGUECRAFTER,
        "Plaguecrafter",
        "{2}{B}",
        &["Human", "Shaman"],
        3,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            // Ruling: every player chooses in turn order, then all the
            // chosen permanents are sacrificed at the same time.
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::ChooseObjects {
                    chooser: PlayerRef::ThatPlayer,
                    filter: creature_or_planeswalker().controlled_by_that_player(),
                    count: Amount::Fixed(1),
                    add_to_chosen: true,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }),
            }.named("chosen"),
            Effect::its_controller_sacrifices(Objects::named("chosen")),
            // "Each player who can't": the one who sacrificed nothing.
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::when(
                    Condition::AmountEquals {
                        amount: Amount::CountEvents {
                            event: EventFilter::new(EventKind::Sacrificed)
                                .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                            window: Window::ThisResolution,
                        },
                        n: 0,
                    },
                    Effect::Discard {
                        player: PlayerRef::ThatPlayer,
                        count: Some(Amount::Fixed(1)),
                    },
                )),
            },
        ]))
        .with_text("When this creature enters, each player sacrifices a creature or planeswalker of their choice. Each player who can't discards a card."),
    )
}
