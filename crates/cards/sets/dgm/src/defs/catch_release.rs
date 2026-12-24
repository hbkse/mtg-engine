use crate::ids::CATCH_RELEASE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec, Together};

// Catch // Release
// Catch ({1}{U}{R}, Sorcery): Gain control of target permanent until end of turn. Untap it. It gains haste until end of turn.
// Release ({4}{R}{W}, Sorcery): Each player sacrifices an artifact, a creature, an enchantment, a land, and a planeswalker of their choice.
// Fuse (You may cast one or both halves of this card from your hand.)
pub fn card() -> CardDefinition {
    let each_type: Vec<ObjectFilter> = [
        CardType::Artifact,
        CardType::Creature,
        CardType::Enchantment,
        CardType::Land,
        CardType::Planeswalker,
    ]
    .iter()
    .map(|t| ObjectFilter::permanent().with_type(*t))
    .collect();
    CardDefinition::split_card(
        CATCH_RELEASE,
        CardDefinition::sorcery(CATCH_RELEASE, "Catch", "{1}{U}{R}").spell(
            vec![TargetSpec::permanent()],
            Effect::seq(vec![
                Effect::GainControl {
                    what: Objects::Target(0),
                    player: PlayerRef::Controller,
                    until_end_of_turn: true,
                },
                Effect::Untap(Objects::Target(0)),
                Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
            ]),
        ),
        CardDefinition::sorcery(CATCH_RELEASE, "Release", "{4}{R}{W}")
            .spell(
                vec![],
                Effect::seq(vec![
                    // Rules 608.2d / 101.4: starting with the active player,
                    // each player chooses a different permanent of theirs
                    // for each listed type, as many types as they can fill
                    // (an artifact creature fills one of them, 609.3) ...
                    Effect::ForEachPlayer {
                        players: PlayerRef::EachPlayer,
                        effect: Box::new(Effect::ChooseObjects {
                            chooser: PlayerRef::ThatPlayer,
                            filter: ObjectFilter::permanent()
                                .controlled_by(ControllerFilter::ThatPlayer)
                                .any_of(each_type.clone()),
                            count: Amount::Fixed(5),
                            add_to_chosen: true,
                            per_type: false,
                            up_to: false,
                            together: vec![Together::EachMatchesADifferent(each_type)],
                        }),
                    }
                    .named("chosen"),
                    // ... then all of them are sacrificed at once (701.21a).
                    Effect::its_controller_sacrifices(Objects::named("chosen")),
                ]),
            )
            .with_keywords(&[Keyword::Fuse]),
    )
}
