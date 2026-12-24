use crate::helpers::*;
use crate::ids::IMPLEMENT_OF_MALICE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Implement of Malice: {B}, Sacrifice this artifact: Target player discards a card. Activate only as a sorcery.
// When this artifact is put into a graveyard from the battlefield, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(IMPLEMENT_OF_MALICE, "Implement of Malice", "{2}")
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{B}"), Cost::SacrificeThis],
                vec![TargetSpec::player()],
                Effect::Discard { player: PlayerRef::Target(0), count: Some(Amount::Fixed(1)) },
            )
            .with_text("{B}, Sacrifice this artifact: Target player discards a card. Activate only as a sorcery."),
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
