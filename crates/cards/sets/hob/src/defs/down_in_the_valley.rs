use crate::helpers::*;
use crate::ids::DOWN_IN_THE_VALLEY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, CardDestination, CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Down in the Valley: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
// I — Search your library for a basic land card, reveal it, put it into your hand, then shuffle.
// II — This Saga gains "Landfall — Whenever a land you control enters, create a 1/1 green Elf creature token."
// III, IV — Elves you control get +1/+0 and gain vigilance until end of turn.
pub fn card() -> CardDefinition {
    let elves = || ObjectFilter::permanent().you_control().subtype("Elf");
    CardDefinition::saga(DOWN_IN_THE_VALLEY, "Down in the Valley", "{2}{G}")
        .with_ability(
            Ability::chapter(&[1], vec![], search_basic_lands(1, CardDestination::Hand))
                .with_text("I — Search your library for a basic land card, reveal it, put it into your hand, then shuffle."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                // No duration: the Saga has it for as long as it's this
                // object (rule 611.2a).
                Effect::Continuous {
                    what: Objects::This,
                    kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        add_abilities: vec![Ability::triggered(
                            landfall(),
                            vec![],
                            Effect::create_tokens(token("hob", token_ids::ELF_1_1_GREEN), 1),
                        )
                        .with_text("Landfall — Whenever a land you control enters, create a 1/1 green Elf creature token.")],
                        ..Default::default()
                    }),
                    until_end_of_turn: false,
                },
            )
            .with_text("II — This Saga gains \"Landfall — Whenever a land you control enters, create a 1/1 green Elf creature token.\""),
        )
        .with_ability(
            Ability::chapter(
                &[3, 4],
                vec![],
                Effect::seq(vec![
                    pump_all(elves(), Amount::Fixed(1)),
                    Effect::gain_keyword(Objects::Matching(elves()), Vigilance),
                ]),
            )
            .with_text("III, IV — Elves you control get +1/+0 and gain vigilance until end of turn."),
        )
}
