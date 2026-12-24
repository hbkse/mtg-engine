use crate::ids::TEFERIS_MOAT;
use mtg_engine_core::ability::{
    Ability, EnterChoiceKind, Keyword, Restriction, StaticAbility, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Teferi's Moat: As this enchantment enters, choose a color.
// Creatures of the chosen color without flying can't attack you.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TEFERIS_MOAT, "Teferi's Moat", "{3}{W}{U}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::creature()
                .chosen_color()
                .without_keyword(Keyword::Flying),
            restriction: Restriction::cant_attack_player(Who::You),
        }))
}
