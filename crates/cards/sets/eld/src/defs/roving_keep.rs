use crate::helpers::*;
use crate::ids::ROVING_KEEP;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Roving Keep: Defender
// {7}: This creature gets +2/+0 and gains trample until end of turn. It can attack this turn as though it didn't have defender.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ROVING_KEEP, "Roving Keep", "{7}", &["Wall"], 5, 7)
        .also_type(CardType::Artifact)
        .with_keywords(&[Defender])
        .with_ability(
            Ability::activated(
                vec![mana("{7}")],
                vec![],
                Effect::seq(vec![
                    Effect::pump_self(2, 0),
                    Effect::gain_keyword(Objects::This, Trample),
                    // Rule 702.3b.
                    Effect::gain_ability(
                        Objects::This,
                        Ability::Static(StaticAbility::AttackAsThoughNoDefender {
                            filter: ObjectFilter::attached_self(),
                        }),
                    ),
                ]),
            )
            .with_text("{7}: This creature gets +2/+0 and gains trample until end of turn. It can attack this turn as though it didn't have defender."),
        )
}
