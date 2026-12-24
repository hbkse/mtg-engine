use crate::ids::FLITTING_GUERRILLA;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Flitting Guerrilla: Flying
// When this creature dies, each player mills two cards. Then you may exile this card. When you do, put target creature or battle card from your graveyard on top of your library. (To mill two cards, a player puts the top two cards of their library into their graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLITTING_GUERRILLA,
        "Flitting Guerrilla",
        "{2}{B}",
        &["Faerie", "Rogue"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_dies(Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::EachPlayer,
                count: Amount::Fixed(2),
            },
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::exile(Objects::This).named("exiled"),
                    // Rule 603.12: "when you do": only if it was exiled.
                    Effect::when(
                        Condition::Matches {
                            what: Objects::named("exiled"),
                            filter: ObjectFilter::card_in_exile(),
                        },
                        Effect::ReflexiveTrigger {
                            targets: vec![TargetSpec::object(
                                ObjectFilter::card_in_graveyard()
                                    .any_type(&[CardType::Creature, CardType::Battle])
                                    .you_control(),
                            )],
                            effect: Box::new(Effect::PutIntoLibrary {
                                what: Objects::Target(0),
                                position: LibraryPosition::Top,
                            }),
                        },
                    ),
                ])),
            },
        ]))
        .with_text("When this creature dies, each player mills two cards. Then you may exile this card. When you do, put target creature or battle card from your graveyard on top of your library."),
    )
}
