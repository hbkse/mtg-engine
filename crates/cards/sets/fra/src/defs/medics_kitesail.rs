use crate::ids::MEDICS_KITESAIL;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Medic's Kitesail: Equipped creature gets +1/+0 and has flying and "Whenever this creature attacks, you gain 1 life." Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(MEDICS_KITESAIL, "Medic's Kitesail", "{2}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
        .with_ability(Ability::grant(ObjectFilter::attached(), Flying))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(
                Ability::when_attacks(Effect::gain_life(1))
                    .with_text("Whenever this creature attacks, you gain 1 life."),
            ),
        }))
}
