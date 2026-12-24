use crate::ids::CRACKDOWN;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Crackdown: Nonwhite creatures with power 3 or greater don't untap during their controllers' untap steps.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CRACKDOWN, "Crackdown", "{2}{W}")
        // Rule 502.3: they stay tapped in the untap step.
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::creature()
                .not_color(Color::White)
                .min_power(3),
            restriction: Restriction::DoesntUntap,
        }))
}
