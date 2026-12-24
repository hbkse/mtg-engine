use crate::helpers::*;
use crate::ids::IPNU_RIVULET;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::*;

// Ipnu Rivulet: {T}: Add {C}.
// {T}, Pay 1 life: Add {U}.
// {1}{U}, {T}, Sacrifice a Desert: Target player mills four cards. (They put the top four cards of their library into their graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::land(IPNU_RIVULET, "Ipnu Rivulet")
        .with_subtypes(&["Desert"])
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(Ability::mana_ability(
            vec![Cost::Tap, Cost::PayLife(1)],
            Effect::add_mana(ManaType::Blue),
        ))
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}{U}"),
                    Cost::Tap,
                    Cost::SacrificeMatching(
                        ObjectFilter::permanent().subtype("Desert").you_control(),
                    ),
                ],
                vec![TargetSpec::player()],
                Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(4),
                },
            )
            .with_text("{1}{U}, {T}, Sacrifice a Desert: Target player mills four cards."),
        )
}
