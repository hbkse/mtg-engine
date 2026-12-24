use crate::helpers::*;
use crate::ids::VOLTAIC_WHIP;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Voltaic Whip: Equipped creature gets +2/+0 and has "Whenever this creature attacks alone, you draw a card and lose 1 life."
// Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(VOLTAIC_WHIP, "Voltaic Whip", "{2}{B}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::triggered(
                    Trigger::attacks_alone(ObjectFilter::attached_self()),
                    vec![],
                    Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
                )
                .with_text(
                    "Whenever this creature attacks alone, you draw a card and lose 1 life.",
                ),
            ),
        }))
}
