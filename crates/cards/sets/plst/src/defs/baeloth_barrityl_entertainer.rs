use crate::helpers::*;
use crate::ids::BAELOTH_BARRITYL_ENTERTAINER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Baeloth Barrityl, Entertainer: Creatures your opponents control with power less than Baeloth Barrityl's power are goaded. (They attack each combat if able and attack a player other than you if able.)
// Whenever a goaded attacking or blocking creature dies, you create a Treasure token.
// Choose a Background (You can have a Background as a second commander.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BAELOTH_BARRITYL_ENTERTAINER,
        "Baeloth Barrityl, Entertainer",
        "{4}{R}",
        &["Elf", "Shaman"],
        2,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::ChooseABackground])
    // Rule 701.15b: goaded for as long as this applies to them (ruling).
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: opponents_creatures().max_power_amount(Amount::Plus(
            Box::new(Amount::Quantity {
                of: Objects::This,
                what: Quantity::Power,
            }),
            -1,
        )),
        restriction: Restriction::Goaded,
    }))
    .with_ability(
        Ability::triggered(
            // Rule 603.10a: as it last existed on the battlefield.
            Trigger::dies(ObjectFilter::creature().goaded(true).in_combat()),
            vec![],
            Effect::create_tokens(token("clb", token_ids::TREASURE), 1),
        )
        .with_text(
            "Whenever a goaded attacking or blocking creature dies, you create a Treasure token.",
        ),
    )
}
