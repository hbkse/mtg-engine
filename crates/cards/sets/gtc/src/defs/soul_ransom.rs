use crate::ids::SOUL_RANSOM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Soul Ransom: Enchant creature
// You control enchanted creature.
// Discard two cards: This Aura's controller sacrifices it, then draws two cards. Only your opponents may activate this ability.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SOUL_RANSOM,
        "Soul Ransom",
        "{2}{U}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::GainControlOfAttached))
    .with_ability(
        Ability::activated(
            vec![Cost::discard_cards(ObjectFilter::card_in_hand(), 2, vec![])],
            vec![],
            // Rule 701.21a: the Aura's controller (not the activator) sacrifices
            // it and draws.
            Effect::seq(vec![
                Effect::its_controller_sacrifices(Objects::This),
                Effect::DrawCards {
                    player: PlayerRef::ControllerOfGranter,
                    count: Amount::Fixed(2),
                },
            ]),
        )
        .activated_by(Activator::Opponents)
        .with_text("Discard two cards: This Aura's controller sacrifices it, then draws two cards. Only your opponents may activate this ability."),
    )
}
