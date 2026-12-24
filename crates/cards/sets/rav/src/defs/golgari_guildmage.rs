use crate::helpers::*;
use crate::ids::GOLGARI_GUILDMAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Golgari Guildmage: {4}{B}, Sacrifice a creature: Return target creature card from your graveyard to your hand.
// {4}{G}: Put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GOLGARI_GUILDMAGE, "Golgari Guildmage", "{B/G}{B/G}", &["Elf", "Shaman"], 2, 2)
        .with_ability(
            Ability::activated(
                vec![mana("{4}{B}"), Cost::SacrificeMatching(creatures_you_control())],
                vec![TargetSpec::object(creature_card_in_your_graveyard())],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("{4}{B}, Sacrifice a creature: Return target creature card from your graveyard to your hand."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{4}{G}")],
                vec![TargetSpec::creature()],
                put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 1),
            )
            .with_text("{4}{G}: Put a +1/+1 counter on target creature."),
        )
}
