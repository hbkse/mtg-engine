use crate::ids::WRECK_REMOVER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wreck Remover: Whenever this creature enters or attacks, exile up to one target card from a graveyard. You gain 1 life.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(WRECK_REMOVER, "Wreck Remover", "{4}", &["Construct"], 3, 4)
        .also_type(mtg_engine_core::card::CardType::Artifact)
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard()).optional()],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)),
                    Effect::gain_life(1),
                ]),
            )
            .with_text("Whenever this creature enters or attacks, exile up to one target card from a graveyard. You gain 1 life."),
        )
        .with_ability(Ability::cycling("{2}"))
}
