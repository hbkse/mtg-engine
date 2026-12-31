use crate::helpers::*;
use crate::ids::AURELIAS_FURY;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Who;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Aurelia's Fury: Aurelia's Fury deals X damage divided as you choose among any number of targets. Tap each creature dealt damage this way. Players dealt damage this way can't cast noncreature spells this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(AURELIAS_FURY, "Aurelia's Fury", "{X}{R}{W}").spell(
        // Rules 601.2b / 601.2d: X is announced, then divided among the targets.
        vec![TargetSpec::any_target().divided_x()],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::Listings,
            }
            .named("damaged"),
            Effect::Tap(Objects::Matching(
                ObjectFilter::creature().among(Objects::named("damaged")),
            )),
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::when(
                    Condition::Happened {
                        event: EventFilter::new(EventKind::DamageDealt)
                            .source(ObjectFilter::attached_self())
                            .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                        window: Window::ThisResolution,
                    },
                    Effect::player_gets(
                        PlayerRef::ThatPlayer,
                        StaticAbility::CantCast {
                            spells: noncreature_spell(),
                            casters: Who::You,
                        },
                    ),
                )),
            },
        ]),
    )
}
