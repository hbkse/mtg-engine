use crate::helpers::*;
use crate::ids::OTHERWORLD_ATLAS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;

// Otherworld Atlas: {T}: Put a charge counter on this artifact.
// {T}: Each player draws a card for each charge counter on this artifact.
pub fn card() -> CardDefinition {
    let charge = || CounterKind::Named("charge".into());
    CardDefinition::artifact(OTHERWORLD_ATLAS, "Otherworld Atlas", "{4}")
        .with_subtypes(&["Book"])
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                put_counters(Objects::This, charge(), 1),
            )
            .with_text("{T}: Put a charge counter on this artifact."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::DrawCards {
                        player: PlayerRef::ThatPlayer,
                        count: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Counters(charge()),
                        },
                    }),
                },
            )
            .with_text("{T}: Each player draws a card for each charge counter on this artifact."),
        )
}
