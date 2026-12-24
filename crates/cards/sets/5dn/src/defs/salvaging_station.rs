use crate::ids::SALVAGING_STATION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Salvaging Station: {T}: Return target noncreature artifact card with mana value 1 or less from your graveyard to the battlefield.
// Whenever a creature dies, you may untap this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SALVAGING_STATION, "Salvaging Station", "{6}")
.with_ability(Ability::activated(vec![Cost::Tap], vec![TargetSpec::object(ObjectFilter::card_in_graveyard().with_type(CardType::Artifact).not_type(CardType::Creature).max_mana_value(1).you_own())], Effect::put_onto_battlefield(Objects::Target(0))).with_text("{T}: Return target noncreature artifact card with mana value 1 or less from your graveyard to the battlefield."))
.with_ability(Ability::triggered(Trigger::dies(ObjectFilter::creature()), vec![], Effect::Optional {
                effect: Box::new(Effect::Untap(Objects::This)),
            }).with_text("Whenever a creature dies, you may untap this artifact."))
}
