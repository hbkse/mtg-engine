use crate::ids::INSIDE_INFORMATION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Inside Information: Exile the top X cards of target opponent's library. You may play those cards this turn. If you cast a spell this way, pay life equal to its mana value rather than pay its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INSIDE_INFORMATION, "Inside Information", "{X}{B}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::exile(Objects::TopOfLibrary {
                of: PlayerRef::Target(0),
                count: Box::new(Amount::X),
            })
            .named("exiled"),
            Effect::MayPlay {
                what: Objects::named("exiled"),
                choose: None,
                until: PlayUntil::EndOfTurn,
                free: false,
                cast_only: false,
                terms: PlayTerms {
                    life_for_mana_value: true,
                    ..Default::default()
                },
            },
        ]),
    )
}
