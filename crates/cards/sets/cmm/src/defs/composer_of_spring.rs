use crate::helpers::*;
use crate::ids::COMPOSER_OF_SPRING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Composer of Spring: Constellation — Whenever an enchantment you control enters, you may put a land card from your hand onto the battlefield tapped. If you control six or more enchantments, instead you may put a creature or land card from your hand onto the battlefield tapped.
pub fn card() -> CardDefinition {
    let put = |types: &[CardType]| Effect::ChooseCards {
        chooser: PlayerRef::Controller,
        from: CardSource::HandOf(PlayerRef::Controller),
        filter: ObjectFilter::card_in_hand().any_type(types),
        min: 0,
        max: 1,
        destination: CardDestination::BattlefieldTapped,
        rest: RestDestination::Stay,
        together: vec![],
    };
    CardDefinition::creature(COMPOSER_OF_SPRING, "Composer of Spring", "{1}{G}", &["Satyr", "Bard"], 1, 3)
        .with_ability(
            Ability::triggered(
                constellation(),
                vec![],
                Effect::if_else(
                    control_at_least(
                        ObjectFilter::permanent().with_type(CardType::Enchantment),
                        6,
                    ),
                    put(&[CardType::Creature, CardType::Land]),
                    put(&[CardType::Land]),
                ),
            )
            .with_text("Constellation — Whenever an enchantment you control enters, you may put a land card from your hand onto the battlefield tapped. If you control six or more enchantments, instead you may put a creature or land card from your hand onto the battlefield tapped."),
        )
}
