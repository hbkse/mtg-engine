use crate::helpers::*;
use crate::ids::SENTINELS_MARK;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Sentinel's Mark: Flash
// Enchant creature
// Enchanted creature gets +1/+2 and has vigilance.
// Addendum — When this Aura enters, if you cast it during your main phase, enchanted creature gains lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SENTINELS_MARK,
        "Sentinel's Mark",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 2))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Vigilance))
    .with_ability(
        // Rule 601.2i: judged as it was cast, kept by the Aura.
        Ability::triggered_if(
            Trigger::this_enters(),
            addendum(),
            vec![],
            Effect::gain_keyword(Objects::Attached, Keyword::Lifelink),
        )
        .with_text("Addendum — When this Aura enters, if you cast it during your main phase, enchanted creature gains lifelink until end of turn."),
    )
}
