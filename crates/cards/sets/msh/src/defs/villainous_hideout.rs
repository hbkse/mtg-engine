use crate::helpers::*;
use crate::ids::VILLAINOUS_HIDEOUT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::mana::{ManaRestriction, ManaType::*};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Villainous Hideout: {T}: Add {C}.
// {T}: Add one mana of any color. Spend this mana only to cast a Villain spell or to activate an ability of a Villain source.
// {3}, {T}: Target Villain you control connives. Activate only as a sorcery. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on that creature.)
pub fn card() -> CardDefinition {
    CardDefinition::land(VILLAINOUS_HIDEOUT, "Villainous Hideout")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            },
            restriction: Some(ManaRestriction {
                spells: Some(ObjectFilter::spell().subtype("Villain")),
                abilities_of: Some(ObjectFilter::in_zone(FilterZone::Any).subtype("Villain")),
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        }))
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{3}"), Cost::Tap],
                vec![TargetSpec::object(ObjectFilter::permanent().subtype("Villain").you_control())],
                Effect::connive_objects(Objects::Target(0)),
            )
            .with_text("{3}, {T}: Target Villain you control connives. Activate only as a sorcery. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on that creature.)"),
        )
}
