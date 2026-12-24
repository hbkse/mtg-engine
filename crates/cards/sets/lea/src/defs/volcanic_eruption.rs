use crate::helpers::*;
use crate::ids::VOLCANIC_ERUPTION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Volcanic Eruption: Destroy X target Mountains. Volcanic Eruption deals damage to each creature and each player equal to the number of Mountains put into a graveyard this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(VOLCANIC_ERUPTION, "Volcanic Eruption", "{X}{U}{U}{U}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().subtype("Mountain")).exactly(Amount::X)],
        Effect::seq(vec![
            Effect::Destroy(Objects::EachTarget).named("destroyed"),
            // Rule 120.4d: one instruction, all at once; only the destroyed
            // Mountains that went to a graveyard count (608.2c).
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Several(vec![
                    DamageTo::Each(ObjectFilter::creature()),
                    DamageTo::Players(PlayerRef::EachPlayer),
                ]),
                amount: count(ObjectFilter::card_in_graveyard().among(Objects::named("destroyed"))),
            },
        ]),
    )
}
