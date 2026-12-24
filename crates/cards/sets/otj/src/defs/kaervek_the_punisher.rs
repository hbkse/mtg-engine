use crate::ids::KAERVEK_THE_PUNISHER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kaervek, the Punisher: Whenever you commit a crime, exile up to one target black card from your graveyard and copy it. You may cast the copy. If you do, you lose 2 life. (Targeting opponents, anything they control, and/or cards in their graveyards is a crime. Copies of permanent spells become tokens.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KAERVEK_THE_PUNISHER,
        "Kaervek, the Punisher",
        "{1}{B}{B}",
        &["Human", "Warlock"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::commits_crime(Who::You),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_control()
                    .color(Color::Black),
            )
            .optional()],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                Effect::cast_copy_of(Objects::named("exiled"), false),
                // "If you do": the copy is the only spell cast as this
                // resolves (rule 608.2g).
                Effect::when(
                    Condition::Happened {
                        event: EventFilter::cast(Who::You, ObjectFilter::spell()),
                        window: Window::ThisResolution,
                    },
                    Effect::LoseLife {
                        player: PlayerRef::Controller,
                        amount: Amount::Fixed(2),
                    },
                ),
            ]),
        )
        .with_text("Whenever you commit a crime, exile up to one target black card from your graveyard and copy it. You may cast the copy. If you do, you lose 2 life."),
    )
}
