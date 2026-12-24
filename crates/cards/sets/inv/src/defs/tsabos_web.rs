use crate::ids::TSABOS_WEB;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Tsabo's Web: When this artifact enters, draw a card.
// Each land with an activated ability that isn't a mana ability doesn't untap during its controller's untap step.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TSABOS_WEB, "Tsabo's Web", "{2}")
        .with_ability(
            Ability::triggered(Trigger::this_enters(), vec![], Effect::draw(1))
                .with_text("When this artifact enters, draw a card."),
        )
        // Rules 502.3, 605.1a.
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::permanent()
                .with_type(CardType::Land)
                .with_activated_abilities(1, false),
            restriction: Restriction::DoesntUntap,
        }))
}
