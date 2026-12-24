use crate::helpers::*;
use crate::ids::MASTERMIND_PLUM;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Mastermind Plum: Whenever Mastermind Plum attacks, exile up to one target card from a graveyard. If an artifact card was exiled this way, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
// Whenever you cast a spell, if mana from a Treasure was spent to cast it, you draw a card and you lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MASTERMIND_PLUM, "Mastermind Plum", "{2}{B}", &["Human", "Wizard"], 2, 2)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard()).optional()],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    Effect::when(
                        Condition::Matches {
                            what: Objects::named("exiled"),
                            filter: ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Artifact),
                        },
                        Effect::create_tokens(token("clu", token_ids::TREASURE), 1),
                    ),
                ]),
            )
            .with_text("Whenever Mastermind Plum attacks, exile up to one target card from a graveyard. If an artifact card was exiled this way, create a Treasure token. (It's an artifact with \"{T}, Sacrifice this token: Add one mana of any color.\")"),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::you_cast(ObjectFilter::spell()),
                Condition::AmountAtLeast {
                    amount: Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::ManaFromSourcesSpentToCast(
                            ObjectFilter::permanent().subtype("Treasure"),
                        ),
                    },
                    n: 1,
                },
                vec![],
                Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
            )
            .with_text("Whenever you cast a spell, if mana from a Treasure was spent to cast it, you draw a card and you lose 1 life."),
        )
}
