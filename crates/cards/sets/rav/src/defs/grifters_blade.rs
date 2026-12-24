use crate::helpers::*;
use crate::ids::GRIFTERS_BLADE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Grifter's Blade: Flash
// As this Equipment enters, choose a creature you control it could be attached to. If you do, it enters attached to that creature.
// Equipped creature gets +1/+1.
// Equip {1}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(GRIFTERS_BLADE, "Grifter's Blade", "{3}", "{1}")
        .with_keywords(&[Keyword::Flash])
        .with_ability(Ability::as_enters_choose_object(
            creatures_you_control(),
            Some(Effect::Attach {
                what: Objects::This,
                to: Objects::named("chosen"),
            }),
        ))
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
}
