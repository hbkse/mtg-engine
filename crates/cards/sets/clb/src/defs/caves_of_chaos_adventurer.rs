use crate::ids::CAVES_OF_CHAOS_ADVENTURER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Caves of Chaos Adventurer: Trample
// When this creature enters, you take the initiative.
// Whenever this creature attacks, exile the top card of your library. If you've completed a dungeon, you may play that card this turn without paying its mana cost. Otherwise, you may play that card this turn.
pub fn card() -> CardDefinition {
    let may_play = |free| Effect::MayPlay {
        what: Objects::named("exiled"),
        choose: None,
        until: PlayUntil::EndOfTurn,
        free,
        cast_only: false,
        terms: Default::default(),
    };
    CardDefinition::creature(CAVES_OF_CHAOS_ADVENTURER, "Caves of Chaos Adventurer", "{3}{R}", &["Human", "Barbarian"], 5, 3)
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::when_enters(Effect::take_the_initiative())
            .with_text("When this creature enters, you take the initiative."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(1)),
                })
                .named("exiled"),
                // Judged now: a dungeon completed later this turn changes
                // nothing, and with one completed, the card can't be played
                // for its mana cost (rulings).
                Effect::if_else(
                    Condition::completed_dungeon(None),
                    may_play(true),
                    may_play(false),
                ),
            ]),
        )
        .with_text("Whenever this creature attacks, exile the top card of your library. If you've completed a dungeon, you may play that card this turn without paying its mana cost. Otherwise, you may play that card this turn."),
    )
}
