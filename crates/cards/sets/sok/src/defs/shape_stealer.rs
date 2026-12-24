use crate::ids::SHAPE_STEALER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::Quantity;
use mtg_engine_core::target::ObjectFilter;

// Shape Stealer: Whenever this creature blocks or becomes blocked by a creature, this creature's base power and toughness become equal to that creature's power and toughness until end of turn.
pub fn card() -> CardDefinition {
    let its = |what: Quantity| Amount::Quantity {
        of: Objects::Triggering,
        what,
    };
    CardDefinition::creature(SHAPE_STEALER, "Shape Stealer", "{U}{U}", &["Shapeshifter", "Spirit"], 1, 1)
.with_ability(Ability::triggered(Trigger::AnyOf(vec![Trigger::Blocks { what: ObjectFilter::attached_self(), each_creature: true, blocked: None }, Trigger::BecomesBlocked { what: ObjectFilter::attached_self(), each_creature: true, by: None }]), vec![],
    Effect::set_base_power_toughness(Objects::This, its(Quantity::Power), its(Quantity::Toughness), true)).with_text("Whenever this creature blocks or becomes blocked by a creature, this creature's base power and toughness become equal to that creature's power and toughness until end of turn."))
}
