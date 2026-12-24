use crate::helpers::*;
use crate::ids::IMPLEMENT_OF_FEROCITY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Implement of Ferocity: {G}, Sacrifice this artifact: Put a +1/+1 counter on target creature. Activate only as a sorcery.
// When this artifact is put into a graveyard from the battlefield, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(IMPLEMENT_OF_FEROCITY, "Implement of Ferocity", "{1}")
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{G}"), Cost::SacrificeThis],
                vec![TargetSpec::creature()],
                plus_one_counter_on(Objects::Target(0)),
            )
            .with_text("{G}, Sacrifice this artifact: Put a +1/+1 counter on target creature. Activate only as a sorcery."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::put_into_graveyard_from(ObjectFilter::attached_self(), FilterZone::Battlefield),
                vec![],
                Effect::draw(1),
            )
            .with_text("When this artifact is put into a graveyard from the battlefield, draw a card."),
        )
}
