use crate::ids::INTERDICT;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};

// Interdict: Counter target activated ability from an artifact, creature, enchantment, or land. That permanent's activated abilities can't be activated this turn. (Mana abilities can't be targeted.)
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INTERDICT, "Interdict", "{1}{U}").spell(
        vec![TargetSpec::with_filter(
            TargetFilter::stack_ability(ControllerFilter::Any)
                .activated_only()
                .from_source(ObjectFilter::permanent().any_type(&[
                    CardType::Artifact,
                    CardType::Creature,
                    CardType::Enchantment,
                    CardType::Land,
                ])),
        )],
        Effect::seq(vec![
            Effect::counter(0),
            Effect::restrict(
                Objects::CounteredAbilitySources,
                Restriction::abilities_cant_be_activated(),
            ),
            Effect::draw(1),
        ]),
    )
}
