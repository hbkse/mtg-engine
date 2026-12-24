use crate::helpers::*;
use crate::ids::PRISTINE_ANGEL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Pristine Angel: Flying
// As long as this creature is untapped, it has protection from artifacts and from each color.
// Whenever you cast a spell, you may untap this creature.
pub fn card() -> CardDefinition {
    let while_untapped =
        |protection: Ability| have(ObjectFilter::attached_self().tapped(false), protection);
    CardDefinition::creature(
        PRISTINE_ANGEL,
        "Pristine Angel",
        "{4}{W}{W}",
        &["Angel"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(while_untapped(protection_from_artifacts()))
    .with_ability(while_untapped(protection_from(Color::White)))
    .with_ability(while_untapped(protection_from(Color::Blue)))
    .with_ability(while_untapped(protection_from(Color::Black)))
    .with_ability(while_untapped(protection_from(Color::Red)))
    .with_ability(while_untapped(protection_from(Color::Green)))
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::Untap(Objects::This)),
            },
        )
        .with_text("Whenever you cast a spell, you may untap this creature."),
    )
}
