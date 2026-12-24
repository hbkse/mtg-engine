use crate::helpers::*;
use crate::ids::HOUR_OF_NEED;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Hour of Need: Strive — This spell costs {1}{U} more to cast for each target beyond the first.
// Exile any number of target creatures. For each creature exiled this way, its controller creates a 4/4 blue Sphinx creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::instant(HOUR_OF_NEED, "Hour of Need", "{2}{U}")
        // Rule 601.2f: determined with the chosen targets.
        .with_ability(Ability::CostsMoreMana {
            mana: cost("{1}{U}"),
            times: Amount::Plus(Box::new(Amount::TargetsChosen), -1),
        })
        .spell(
            vec![TargetSpec::creature().any_number()],
            Effect::seq(vec![
                Effect::exile(Objects::EachTarget),
                // Rule 701.13: counted per controller as each was exiled.
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::create_tokens_for(
                        PlayerRef::ThatPlayer,
                        token("jou", token_ids::SPHINX_4_4_BLUE),
                        Amount::CountEvents {
                            event: EventFilter::new(EventKind::ZoneChange)
                                .from(FilterZone::Battlefield)
                                .to(FilterZone::Exile)
                                .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                            window: Window::ThisResolution,
                        },
                    )),
                },
            ]),
        )
}
