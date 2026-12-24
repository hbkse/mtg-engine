use crate::tokens::creature;
use mtg_engine_core::ability::{Ability, Keyword::Haste, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

/// A 0/1 red Elemental creature token with "At the beginning of your upkeep,
/// sacrifice this creature and return target card named Rekindling Phoenix
/// from your graveyard to the battlefield. It gains haste until end of turn."
pub fn token() -> CardDefinition {
    creature("Elemental", &[Color::Red], &["Elemental"], 0, 1).with_ability(
        // With no Phoenix in the graveyard the ability has no legal target
        // and is removed from the stack (608.2b): the token isn't sacrificed.
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Creature)
                    .named("Rekindling Phoenix"),
            )],
            Effect::seq(vec![
                Effect::sacrifice(Objects::This),
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
                // The target now refers to the card on the battlefield (400.7j).
                Effect::gain_keyword(Objects::Target(0), Haste),
            ]),
        )
        .with_text("At the beginning of your upkeep, sacrifice this creature and return target card named Rekindling Phoenix from your graveyard to the battlefield. It gains haste until end of turn."),
    )
}
