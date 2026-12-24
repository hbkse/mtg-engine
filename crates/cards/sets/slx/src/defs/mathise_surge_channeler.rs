use crate::helpers::*;
use crate::ids::MATHISE_SURGE_CHANNELER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mathise, Surge Channeler: Whenever you cast an instant or sorcery spell with mana value 3 or greater, roll a d20.
// 1-9 | Each player draws a card.
// 10-19 | You draw a card.
// 20 | Copy that spell. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MATHISE_SURGE_CHANNELER, "Mathise, Surge Channeler", "{2}{U}", &["Human", "Elf", "Shaman", "Sorcerer"], 1, 1)
        .legendary()
        // Rules 706.1 / 706.3a.
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(instant_or_sorcery_spell().min_mana_value(3)),
                vec![],
                Effect::roll_die(
                    20,
                    vec![
                        (
                            1,
                            9,
                            Effect::DrawCards {
                                player: PlayerRef::EachPlayer,
                                count: Amount::Fixed(1),
                            },
                        ),
                        (10, 19, Effect::draw(1)),
                        (20, 20, Effect::copy_spell(Objects::Triggering)),
                    ],
                ),
            )
            .with_text("Whenever you cast an instant or sorcery spell with mana value 3 or greater, roll a d20."),
        )
}
