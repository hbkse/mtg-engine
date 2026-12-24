use crate::helpers::*;
use crate::ids::KATILDA_DAWNHART_PRIME;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Katilda, Dawnhart Prime: Protection from Werewolves
// Human creatures you control have "{T}: Add one mana of any of this creature's colors."
// {4}{G}{W}, {T}: Put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KATILDA_DAWNHART_PRIME,
        "Katilda, Dawnhart Prime",
        "{G}{W}",
        &["Human", "Warlock"],
        1,
        1,
    )
    .legendary()
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).subtype("Werewolf"),
    ))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creatures_you_control().subtype("Human"),
        ability: Box::new(tap_mana_ability(Effect::produce(
            ManaProduce::any_combination_of_colors_of(
                Amount::Fixed(1),
                ObjectFilter::attached_self(),
            ),
        ))),
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{4}{G}{W}"), Cost::Tap],
            vec![],
            plus_one_counter_on(Objects::Matching(creatures_you_control())),
        )
        .with_text("{4}{G}{W}, {T}: Put a +1/+1 counter on each creature you control."),
    )
}
