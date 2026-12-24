use crate::ids::TANGLED_SKYLINE;
use mtg_engine_core::ability::{Ability, Keyword::Reach};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// Tangled Skyline: When this enchantment enters, you gain 5 life and incubate 5. (Create an Incubator token with five +1/+1 counters on it and "{2}: Transform this token." It transforms into a 0/0 Phyrexian artifact creature.)
// Phyrexians you control have reach.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TANGLED_SKYLINE, "Tangled Skyline", "{4}{G}")
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::gain_life(5),
                Effect::incubate(Amount::Fixed(5)),
            ]))
            .with_text("When this enchantment enters, you gain 5 life and incubate 5."),
        )
        .with_ability(Ability::grant(
            ObjectFilter::permanent().subtype("Phyrexian").you_control(),
            Reach,
        ))
}
