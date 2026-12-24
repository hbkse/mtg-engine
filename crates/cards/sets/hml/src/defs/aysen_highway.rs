use crate::ids::AYSEN_HIGHWAY;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Aysen Highway: White creatures have plainswalk. (They can't be blocked as long as defending player controls a Plains.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(AYSEN_HIGHWAY, "Aysen Highway", "{3}{W}{W}{W}").with_ability(
        Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::creature().color(Color::White),
            ability: Box::new(Ability::landwalk_of_type("Plains")),
        }),
    )
}
