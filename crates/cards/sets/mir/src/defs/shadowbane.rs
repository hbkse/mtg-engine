use crate::ids::SHADOWBANE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, Condition, DamageShield, DamageTo, Effect, Objects, PlayerRef,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Shadowbane: The next time a source of your choice would deal damage to you and/or creatures you control this turn, prevent that damage. If damage from a black source is prevented this way, you gain that much life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SHADOWBANE, "Shadowbane", "{1}{W}").spell(
        vec![],
        DamageShield::to(DamageTo::Several(vec![
            DamageTo::Players(PlayerRef::Controller),
            DamageTo::Each(ObjectFilter::creature().you_control()),
        ]))
        .next_time()
        .then(Effect::when(
            Condition::Matches {
                what: Objects::DamageSource,
                filter: ObjectFilter::in_zone(FilterZone::Any).color(Color::Black),
            },
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::EventAmount,
            },
        ))
        .from_chosen_source(ObjectFilter::in_zone(FilterZone::Any)),
    )
}
