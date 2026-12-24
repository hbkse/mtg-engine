use crate::helpers::*;
use crate::ids::LITTJARA_GLADE_WARDEN;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Littjara Glade-Warden: Changeling
// {2}{G}, {T}, Exile a creature card from your graveyard: Put two +1/+1 counters on target creature. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LITTJARA_GLADE_WARDEN,
        "Littjara Glade-Warden",
        "{3}{G}",
        &["Shapeshifter"],
        3,
        3,
    )
    .with_keywords(&[Changeling])
    .with_ability(
        Ability::activated_sorcery(
            vec![
                mana("{2}{G}"),
                Cost::Tap,
                Cost::ExileMatching(creature_card_in_your_graveyard()),
            ],
            vec![TargetSpec::creature()],
            put_counters(Objects::Target(0), CounterKind::PlusOnePlusOne, 2),
        )
        .with_text("{2}{G}, {T}, Exile a creature card from your graveyard: Put two +1/+1 counters on target creature. Activate only as a sorcery."),
    )
}
