use crate::helpers::*;
use crate::ids::TWIST_ALLEGIANCE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Twist Allegiance: You and target opponent each gain control of all creatures the other controls until end of turn. Untap those creatures. Those creatures gain haste until end of turn.
pub fn card() -> CardDefinition {
    let take = |what: &'static str, player: PlayerRef| Effect::GainControl {
        what: Objects::named(what),
        player,
        until_end_of_turn: true,
    };
    CardDefinition::sorcery(TWIST_ALLEGIANCE, "Twist Allegiance", "{6}{R}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::call("yours", Objects::Matching(creatures_you_control())),
            Effect::call(
                "theirs",
                Objects::Matching(ObjectFilter::creature().controlled_by_target(0)),
            ),
            take("yours", PlayerRef::Target(0)),
            take("theirs", PlayerRef::Controller),
            Effect::call(
                "those",
                Objects::Matching(ObjectFilter::creature().any_of(vec![
                    ObjectFilter::creature().among(Objects::named("yours")),
                    ObjectFilter::creature().among(Objects::named("theirs")),
                ])),
            ),
            Effect::Untap(Objects::named("those")),
            Effect::gain_keyword(Objects::named("those"), Keyword::Haste),
        ]),
    )
}
