use crate::helpers::*;
use crate::ids::GHEN_ARCANUM_WEAVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ghen, Arcanum Weaver: {R}{W}{B}, {T}, Sacrifice an enchantment: Return target enchantment card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GHEN_ARCANUM_WEAVER, "Ghen, Arcanum Weaver", "{R}{W}{B}", &["Human", "Wizard"], 2, 3)
    .legendary()
    .with_ability(
        Ability::activated(
            vec![
                mana("{R}{W}{B}"),
                Cost::Tap,
                Cost::SacrificeMatching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Enchantment)
                        .you_control(),
                ),
            ],
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Enchantment)
                    .you_own(),
            )],
            Effect::put_onto_battlefield(Objects::Target(0)),
        )
        .with_text("{R}{W}{B}, {T}, Sacrifice an enchantment: Return target enchantment card from your graveyard to the battlefield."),
    )
}
