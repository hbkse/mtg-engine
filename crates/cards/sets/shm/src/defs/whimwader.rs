use crate::ids::WHIMWADER;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Whimwader: This creature can't attack unless defending player controls a blue permanent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WHIMWADER, "Whimwader", "{4}{U}", &["Elemental"], 6, 4).with_ability(
        // Rule 508.1c.
        Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::cant_attack_unless_defending_player_controls(
                ObjectFilter::permanent().color(Color::Blue),
            ),
        }),
    )
}
