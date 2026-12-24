use crate::helpers::*;
use crate::ids::AURIOK_REPLICA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Auriok Replica: {W}, Sacrifice this creature: Prevent all damage a source of your choice would deal to you this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AURIOK_REPLICA, "Auriok Replica", "{3}", &["Cleric"], 2, 2)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![mana("{W}"), Cost::SacrificeThis],
                vec![],
                // Rules 609.7a / 609.7b: the source is chosen as it resolves;
                // all its damage to you this turn is prevented.
                DamageShield::to(DamageTo::Players(PlayerRef::Controller))
                    .from_chosen_source(ObjectFilter::in_zone(FilterZone::Any)),
            )
            .with_text("{W}, Sacrifice this creature: Prevent all damage a source of your choice would deal to you this turn."),
        )
}
