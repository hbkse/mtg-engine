use crate::ids::DREAD_RETURN;
use mtg_engine_core::ability::{Ability, Cost, KeywordCost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dread Return: Return target creature card from your graveyard to the battlefield.
// Flashback—Sacrifice three creatures. (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    let creature = || Cost::SacrificeMatching(ObjectFilter::creature().you_control());
    CardDefinition::sorcery(DREAD_RETURN, "Dread Return", "{2}{B}{B}")
        .with_ability(Ability::Flashback(KeywordCost::Mana(ManaCost::default())))
        .with_ability(Ability::FlashbackAdditionalCost(creature()))
        .with_ability(Ability::FlashbackAdditionalCost(creature()))
        .with_ability(Ability::FlashbackAdditionalCost(creature()))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_control()
                    .with_type(CardType::Creature),
            )],
            Effect::put_onto_battlefield(Objects::Target(0)),
        )
}
