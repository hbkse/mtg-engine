use crate::helpers::*;
use crate::ids::EDGAR_CHARMED_GROOM_EDGAR_MARKOVS_COFFIN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity, That};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Edgar, Charmed Groom: Other Vampires you control get +1/+1.
// When Edgar dies, return it to the battlefield transformed under its owner's control.
// // Edgar Markov's Coffin: At the beginning of your upkeep, create a 1/1 white and black Vampire creature token with lifelink and put a bloodline counter on Edgar Markov's Coffin. Then if there are three or more bloodline counters on it, remove those counters and transform it.
pub fn card() -> CardDefinition {
    let bloodlines = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(named("bloodline")),
    };
    CardDefinition::creature(
        EDGAR_CHARMED_GROOM_EDGAR_MARKOVS_COFFIN,
        "Edgar, Charmed Groom",
        "{2}{W}{B}",
        &["Vampire", "Noble"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::anthem(
        ObjectFilter::permanent().subtype("Vampire").you_control().other(),
        1,
        1,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached_self()),
            vec![],
            Effect::put_onto_battlefield_transformed(
                Objects::Triggering,
                PlayerRef::OwnerOf(That::Triggering),
                None,
            ),
        )
        .with_text("When Edgar dies, return it to the battlefield transformed under its owner's control."),
    )
    .with_back_face(
        CardDefinition::artifact(
            EDGAR_CHARMED_GROOM_EDGAR_MARKOVS_COFFIN,
            "Edgar Markov's Coffin",
            "",
        )
        .legendary()
        .with_color_indicator(&[Color::White, Color::Black])
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::seq(vec![
                    Effect::create_tokens(
                        token("vow", token_ids::VAMPIRE_1_1_WHITE_BLACK),
                        1,
                    ),
                    put_counters(Objects::This, named("bloodline"), 1),
                    Effect::when(
                        Condition::AmountAtLeast {
                            amount: bloodlines(),
                            n: 3,
                        },
                        Effect::seq(vec![
                            Effect::RemoveCounters {
                                from: Objects::This,
                                counter: named("bloodline"),
                                count: bloodlines(),
                            },
                            Effect::Transform(Objects::This),
                        ]),
                    ),
                ]),
            )
            .with_text("At the beginning of your upkeep, create a 1/1 white and black Vampire creature token with lifelink and put a bloodline counter on Edgar Markov's Coffin. Then if there are three or more bloodline counters on it, remove those counters and transform it."),
        ),
    )
}
