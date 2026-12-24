use crate::helpers::*;
use crate::ids::SEA_HAG_AQUATIC_INGRESS;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Sea Hag: When this creature enters, creatures your opponents control get -4/-0 until end of turn.
// // Aquatic Ingress: Up to two target creatures each get +1/+0 until end of turn and can't be blocked this turn. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SEA_HAG_AQUATIC_INGRESS, "Sea Hag", "{4}{U}", &["Hag"], 3, 5)
        .with_ability(
            Ability::when_enters(pump_all(opponents_creatures(), Amount::Fixed(-4))).with_text("When this creature enters, creatures your opponents control get -4/-0 until end of turn."),
        )
        .with_adventure(
            CardDefinition::instant(SEA_HAG_AQUATIC_INGRESS, "Aquatic Ingress", "{2}{U}")
                .with_subtypes(&["Adventure"])
                .spell(
                    vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
                    Effect::seq(vec![
                        Effect::pump(Objects::EachTarget, 1, 0),
                        Effect::restrict(Objects::EachTarget, Restriction::CantBeBlocked),
                    ]),
                ),
        )
}
