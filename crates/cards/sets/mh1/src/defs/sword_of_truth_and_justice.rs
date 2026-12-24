use crate::helpers::*;
use crate::ids::SWORD_OF_TRUTH_AND_JUSTICE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Sword of Truth and Justice: Equipped creature gets +2/+2 and has protection from white and from blue.
// Whenever equipped creature deals combat damage to a player, put a +1/+1 counter on a creature you control, then proliferate. (Choose any number of permanents and/or players, then give each another counter of each kind already there.)
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(SWORD_OF_TRUTH_AND_JUSTICE, "Sword of Truth and Justice", "{3}", "{2}")
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(have(ObjectFilter::attached(), protection_from(Color::White)))
    .with_ability(have(ObjectFilter::attached(), protection_from(Color::Blue)))
    .with_ability(
        Ability::triggered(
            equipped_hits_player(),
            vec![],
            Effect::seq(vec![
                // Chosen on resolution, not targeted.
                Effect::choose_objects(PlayerRef::Controller, creatures_you_control(), 1)
                    .named("chosen"),
                plus_one_counter(Objects::named("chosen")),
                Effect::Proliferate,
            ]),
        )
        .with_text("Whenever equipped creature deals combat damage to a player, put a +1/+1 counter on a creature you control, then proliferate."),
    )
}
