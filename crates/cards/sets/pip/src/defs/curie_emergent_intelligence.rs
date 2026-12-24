use crate::helpers::*;
use crate::ids::CURIE_EMERGENT_INTELLIGENCE;
use mtg_engine_core::ability::{Ability, CopyExceptions, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::Predicate;

// Curie, Emergent Intelligence: Whenever Curie deals combat damage to a player, draw cards equal to its base power.
// {1}{U}, Exile another nontoken artifact creature you control: Curie becomes a copy of the exiled creature, except it has "Whenever this creature deals combat damage to a player, draw cards equal to its base power."
pub fn card() -> CardDefinition {
    let draws = |text: &str| {
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                // Rule 208.4b, as it is or last existed (608.2h).
                count: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::BasePower,
                },
            },
        )
        .with_text(text)
    };
    CardDefinition::creature(CURIE_EMERGENT_INTELLIGENCE, "Curie, Emergent Intelligence", "{1}{U}", &["Robot"], 1, 3)
        .also_type(CardType::Artifact)
        .legendary()
        .with_ability(draws("Whenever Curie deals combat damage to a player, draw cards equal to its base power."))
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}{U}"),
                    Cost::ExileMatching(
                        creatures_you_control()
                            .with(Predicate::Type(vec![CardType::Artifact]))
                            .token(false)
                            .other(),
                    ),
                ],
                vec![],
                // Rules 707.2 / 608.2h: the creature as it was on the
                // battlefield (what it was copying, if anything), not the card.
                Effect::BecomeCopy {
                    what: Objects::This,
                    of: Objects::PermanentsPaidForCost,
                    except: CopyExceptions {
                        add_abilities: vec![draws("Whenever this creature deals combat damage to a player, draw cards equal to its base power.")],
                        ..Default::default()
                    },
                    keep_this_ability: false,
                    until_end_of_turn: false,
                },
            )
            .with_text("{1}{U}, Exile another nontoken artifact creature you control: Curie becomes a copy of the exiled creature, except it has \"Whenever this creature deals combat damage to a player, draw cards equal to its base power.\""),
        )
}
