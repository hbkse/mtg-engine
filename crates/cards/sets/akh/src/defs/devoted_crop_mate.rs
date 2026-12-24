use crate::helpers::*;
use crate::ids::DEVOTED_CROP_MATE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// You may exert this creature as it attacks. When you do, return target creature card with mana value 2 or less from your graveyard to the battlefield. (An exerted creature won't untap during your next untap step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEVOTED_CROP_MATE,
        "Devoted Crop-Mate",
        "{2}{W}",
        &["Human", "Warrior"],
        3,
        2,
    )
    .with_ability(Ability::exert_as_it_attacks())
    // Rules 701.43d / 607.2h: the linked "when you do".
    .with_ability(
        Ability::triggered(
            Trigger::exerted_as_it_attacks(),
            vec![TargetSpec::object(
                creature_card_in_your_graveyard().max_mana_value(2),
            )],
            Effect::put_onto_battlefield(Objects::Target(0)),
        )
        .with_text("When you do, return target creature card with mana value 2 or less from your graveyard to the battlefield."),
    )
}
