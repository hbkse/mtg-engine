use crate::helpers::*;
use crate::ids::PROGENITORS_ICON;
use mtg_engine_core::ability::{Ability, Cost, EnterChoiceKind, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Progenitor's Icon: As this artifact enters, choose a creature type.
// {T}: Add one mana of any color.
// {T}: The next spell of the chosen type you cast this turn can be cast as though it had flash.
pub fn card() -> CardDefinition {
    let spells = || ObjectFilter::spell().chosen_type();
    CardDefinition::artifact(PROGENITORS_ICON, "Progenitor's Icon", "{3}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                // Rules 611.2f / 601.3: a one-use casting permission.
                Effect::NextSpellThisTurn {
                    spells: spells(),
                    ability: Box::new(Ability::Static(StaticAbility::CastAsThoughFlash {
                        spells: spells(),
                    })),
                },
            )
            .with_text("{T}: The next spell of the chosen type you cast this turn can be cast as though it had flash."),
        )
}
