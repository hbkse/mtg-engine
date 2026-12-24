use crate::helpers::*;
use crate::ids::MORIOK_REPLICA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Moriok Replica: {1}{B}, Sacrifice this creature: You draw two cards and you lose 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MORIOK_REPLICA, "Moriok Replica", "{3}", &["Warrior"], 2, 2)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![mana("{1}{B}"), Cost::SacrificeThis],
                vec![],
                Effect::seq(vec![Effect::draw(2), lose(2, PlayerRef::Controller)]),
            )
            .with_text("{1}{B}, Sacrifice this creature: You draw two cards and you lose 2 life."),
        )
}
