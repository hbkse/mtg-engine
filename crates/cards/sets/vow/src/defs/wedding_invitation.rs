use crate::ids::WEDDING_INVITATION;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Lifelink, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wedding Invitation: When this artifact enters, draw a card.
// {T}, Sacrifice this artifact: Target creature can't be blocked this turn. If it's a Vampire, it also gains lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WEDDING_INVITATION, "Wedding Invitation", "{2}")
        .with_ability(
            Ability::when_enters(Effect::draw(1))
                .with_text("When this artifact enters, draw a card."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
                    Effect::when(
                        Condition::Matches {
                            what: Objects::Target(0),
                            filter: ObjectFilter::permanent().subtype("Vampire"),
                        },
                        Effect::gain_keyword(Objects::Target(0), Lifelink),
                    ),
                ]),
            )
            .with_text("{T}, Sacrifice this artifact: Target creature can't be blocked this turn. If it's a Vampire, it also gains lifelink until end of turn."),
        )
}
