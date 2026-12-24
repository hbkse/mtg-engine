use crate::ids::FOGGY_SWAMP_VISIONS;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::Creature};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Foggy Swamp Visions: As an additional cost to cast this spell, waterbend {X}. (While paying a waterbend cost, you can tap your artifacts and creatures to help. Each one pays for {1}.)
// Exile X target creature cards from graveyards. For each creature card exiled this way, create a token that's a copy of it. At the beginning of your next end step, sacrifice those tokens.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FOGGY_SWAMP_VISIONS, "Foggy Swamp Visions", "{1}{B}{B}")
        .with_ability(Ability::AdditionalCost(Cost::waterbend("{X}")))
        .spell(
            vec![
                TargetSpec::object(ObjectFilter::card_in_graveyard().with_type(Creature))
                    .exactly(Amount::X),
            ],
            Effect::seq(vec![
                Effect::exile(Objects::EachTarget).named("exiled"),
                // Rule 707.2 / 111.5: a copy of each card exiled this way
                // (all of them are creature cards).
                Effect::CreateTokenCopies {
                    attached_to: None,
                    of: Objects::named("exiled"),
                    count: 1.into(),
                    extra: vec![],
                    extra_subtypes: vec![],
                    player: None,
                    except: Default::default(),
                    tapped: false,
                }
                .named("created"),
                // Rule 603.7c: "those tokens" are the ones this spell put
                // onto the battlefield (however many), still there.
                Effect::Delayed {
                    at: DelayedAt::NextTime(Box::new(Trigger::your_end_step())),
                    effect: Box::new(Effect::sacrifice(Objects::named("created"))),
                    targets: vec![],
                    this_turn: false,
                },
            ]),
        )
}
