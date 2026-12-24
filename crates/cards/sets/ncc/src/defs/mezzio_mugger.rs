use crate::ids::MEZZIO_MUGGER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef};

// Mezzio Mugger: Whenever this creature attacks, exile the top card of each player's library. You may play those cards this turn, and you may spend mana as though it were mana of any color to cast those spells.
// Blitz {2}{R} (If you cast this spell for its blitz cost, it gains haste and "When this creature dies, draw a card." Sacrifice it at the beginning of the next end step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MEZZIO_MUGGER,
        "Mezzio Mugger",
        "{4}{R}",
        &["Lizard", "Rogue"],
        3,
        3,
    )
    .with_ability(
        Ability::when_attacks(Effect::seq(vec![
            Effect::exile(Objects::TopOfLibrary {
                of: PlayerRef::EachPlayer,
                count: Box::new(Amount::Fixed(1)),
            })
            .named("exiled"),
            Effect::MayPlay {
                what: Objects::named("exiled"),
                choose: None,
                until: PlayUntil::EndOfTurn,
                free: false,
                cast_only: false,
                terms: PlayTerms {
                    any_color: true,
                    ..Default::default()
                },
            },
        ]))
        .with_text("Whenever this creature attacks, exile the top card of each player's library. You may play those cards this turn, and you may spend mana as though it were mana of any color to cast those spells."),
    )
    .blitz("{2}{R}")
}
