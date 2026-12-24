use crate::ids::SELECTIVE_OBLITERATION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Selective Obliteration: Each player chooses a color. Then exile each permanent unless it's colorless or it's only the color its controller chose.
pub fn card() -> CardDefinition {
    // What the player who just chose keeps: their permanents that are only
    // the color they chose.
    let keep = |c: Color| {
        Effect::when(
            Condition::ChosenColorIs(c),
            Effect::call(
                "kept",
                Objects::Matching(ObjectFilter::permanent().any_of(vec![
                    // What the players before them keep.
                    ObjectFilter::permanent().among(Objects::named("kept")),
                    ObjectFilter::permanent()
                        .controlled_by_that_player()
                        .monocolored()
                        .color(c),
                ])),
            ),
        )
    };
    CardDefinition::sorcery(
        SELECTIVE_OBLITERATION,
        "Selective Obliteration",
        "{3}{C}{C}",
    )
    .spell(
        vec![],
        Effect::seq(vec![
            // Rule 101.4: in turn order, the active player first, each
            // knowing what the players before them chose.
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::seq(
                    std::iter::once(Effect::ChosenBy {
                        chooser: PlayerRef::ThatPlayer,
                        effect: Box::new(Effect::ChooseColor),
                    })
                    .chain(Color::ALL.map(keep))
                    .collect(),
                )),
            },
            Effect::exile(Objects::Matching(
                ObjectFilter::permanent()
                    .with(Predicate::Not(Box::new(Predicate::ColorCount {
                        min: None,
                        max: Some(0),
                    })))
                    .other_than(Objects::named("kept")),
            )),
        ]),
    )
}
