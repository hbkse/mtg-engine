use crate::helpers::*;
use crate::ids::AETHER_VIAL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::CardSource;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::RestDestination;
use mtg_engine_core::target::ObjectFilter;

// Aether Vial: At the beginning of your upkeep, you may put a charge counter on this artifact.
// {T}: You may put a creature card with mana value equal to the number of charge counters on this artifact from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(AETHER_VIAL, "Aether Vial", "{1}")
.with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::Optional {
                    effect: Box::new(put_counters(Objects::This, named("charge"), 1)),
                },
            )
            .with_text("At the beginning of your upkeep, you may put a charge counter on this artifact."),
        )
.with_ability(Ability::activated(vec![Cost::Tap], vec![], Effect::ChooseCards { chooser: PlayerRef::Controller, from: CardSource::HandOf(PlayerRef::Controller), filter: ObjectFilter::card_in_hand().with_type(CardType::Creature).mana_value_amount(charge_counters()), min: 0, max: 1, destination: CardDestination::Battlefield, rest: RestDestination::Stay, together: vec![] }).with_text("{T}: You may put a creature card with mana value equal to the number of charge counters on this artifact from your hand onto the battlefield."))
}
