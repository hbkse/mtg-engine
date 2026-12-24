use crate::helpers::*;
use crate::ids::STORMSCAPE_MASTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Stormscape Master: {W}{W}, {T}: Target creature gains protection from the color of your choice until end of turn.
// {B}{B}, {T}: Target player loses 2 life and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STORMSCAPE_MASTER, "Stormscape Master", "{2}{U}{U}", &["Human", "Wizard"], 2, 2)
        .with_ability(
            Ability::activated(
                vec![mana("{W}{W}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::ChooseColor,
                    // Rules 608.2d / 611.2c: the chosen color is fixed into
                    // the granted protection (702.16a).
                    Effect::gain_ability(
                        Objects::Target(0),
                        Ability::ProtectionFrom(
                            ObjectFilter::in_zone(FilterZone::Any).chosen_color(),
                        ),
                    ),
                ]),
            )
            .with_text("{W}{W}, {T}: Target creature gains protection from the color of your choice until end of turn."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{B}{B}"), Cost::Tap],
                vec![TargetSpec::player()],
                Effect::seq(vec![lose(2, PlayerRef::Target(0)), Effect::gain_life(2)]),
            )
            .with_text("{B}{B}, {T}: Target player loses 2 life and you gain 2 life."),
        )
}
