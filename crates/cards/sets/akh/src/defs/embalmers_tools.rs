use crate::helpers::*;
use crate::ids::EMBALMERS_TOOLS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Embalmer's Tools: Activated abilities of creature cards in your graveyard cost {1} less to activate.
// Tap an untapped Zombie you control: Target player mills a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(EMBALMERS_TOOLS, "Embalmer's Tools", "{2}")
        .with_ability(Ability::Static(StaticAbility::activation_cost_reduction(
            creature_card_in_your_graveyard(),
            Amount::Fixed(1),
        )))
        .with_ability(
            Ability::activated(
                vec![Cost::tap_matching(
                    ObjectFilter::permanent().subtype("Zombie").you_control(),
                    1,
                )],
                vec![TargetSpec::player()],
                Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("Tap an untapped Zombie you control: Target player mills a card."),
        )
}
